//! Daily caps on prompt generation, which costs money on every call.
//!
//! A generation costs about $0.0001 on Claude Haiku 5.5 and, at the 600-token
//! output cap, at most about $0.0004. Counts reset at 00:00 UTC.

use chrono::{DateTime, Days, NaiveTime, SecondsFormat, Utc};
use journal_common::lambda_http::{Body, Response};
use journal_common::serde_json::{json, Value};
use tracing::warn;

/// Most generations all free users together can make in a day, so that opening
/// many accounts can't run up the bill. Override with DAILY_GENERATION_CEILING.
pub const DEFAULT_CEILING: u32 = 500;

const EVERYONE: &str = "global";

/// How long a day's counter is kept before DynamoDB expires it.
const KEEP_DAYS: i64 = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tier {
    Free,
    Plus,
    Pro,
    Unlimited,
}

impl Tier {
    /// Anything unrecognised is treated as free.
    pub fn from_name(name: Option<&str>) -> Self {
        match name {
            Some("plus") => Tier::Plus,
            Some("pro") => Tier::Pro,
            Some("unlimited") => Tier::Unlimited,
            _ => Tier::Free,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Tier::Free => "free",
            Tier::Plus => "plus",
            Tier::Pro => "pro",
            Tier::Unlimited => "unlimited",
        }
    }

    pub fn daily_limit(self) -> Option<u32> {
        match self {
            Tier::Free => Some(5),
            Tier::Plus => Some(25),
            Tier::Pro => Some(100),
            Tier::Unlimited => None,
        }
    }
}

pub trait UsageStore {
    /// The caller's plan.
    async fn tier(&self, owner: &str) -> Result<Tier, String>;
    /// Atomically adds one to the day's counter unless it has reached `limit`.
    /// Returns the new total, or `None` when the counter is full.
    async fn take(&self, owner: &str, day: &str, limit: u32, expires_at: i64) -> Result<Option<u32>, String>;
    /// Takes one back off the day's counter.
    async fn give_back(&self, owner: &str, day: &str) -> Result<(), String>;
}

/// What the caller has left today. `limit` and `remaining` are `None` when uncapped.
#[derive(Debug, PartialEq)]
pub struct Allowance {
    pub tier: Tier,
    pub limit: Option<u32>,
    pub remaining: Option<u32>,
    pub resets_at: DateTime<Utc>,
    day: String,
}

impl Allowance {
    pub fn to_json(&self) -> Value {
        json!({
            "tier": self.tier.name(),
            "limit": self.limit,
            "remaining": self.remaining,
            "resets_at": self.resets_at.to_rfc3339_opts(SecondsFormat::Secs, true),
        })
    }
}

#[derive(Debug)]
pub enum Refusal {
    /// The caller has used today's allowance.
    DailyLimit(Allowance),
    /// Free users together have reached the daily ceiling.
    AtCapacity { resets_at: DateTime<Utc> },
    /// Usage couldn't be checked, so nothing is spent.
    Unavailable(String),
}

fn next_midnight(now: DateTime<Utc>) -> DateTime<Utc> {
    let tomorrow = now.date_naive().checked_add_days(Days::new(1)).unwrap_or(now.date_naive());
    tomorrow.and_time(NaiveTime::MIN).and_utc()
}

/// Claims one generation for `owner`, before any money is spent.
pub async fn reserve<S: UsageStore>(
    store: &S,
    owner: &str,
    is_admin: bool,
    ceiling: u32,
    now: DateTime<Utc>,
) -> Result<Allowance, Refusal> {
    let tier = if is_admin {
        Tier::Unlimited
    } else {
        store.tier(owner).await.map_err(Refusal::Unavailable)?
    };
    let resets_at = next_midnight(now);
    let day = now.format("%Y-%m-%d").to_string();
    let expires_at = resets_at.timestamp() + KEEP_DAYS * 86_400;
    let limit = tier.daily_limit();
    let mut allowance = Allowance { tier, limit, remaining: limit, resets_at, day };

    let Some(limit) = limit else {
        return Ok(allowance);
    };

    let used = store
        .take(owner, &allowance.day, limit, expires_at)
        .await
        .map_err(Refusal::Unavailable)?;
    let Some(used) = used else {
        allowance.remaining = Some(0);
        return Err(Refusal::DailyLimit(allowance));
    };
    allowance.remaining = Some(limit.saturating_sub(used));

    if tier == Tier::Free {
        let refusal = match store.take(EVERYONE, &allowance.day, ceiling, expires_at).await {
            Ok(Some(_)) => None,
            Ok(None) => Some(Refusal::AtCapacity { resets_at }),
            Err(e) => Some(Refusal::Unavailable(e)),
        };
        if let Some(refusal) = refusal {
            give_back(store, owner, &allowance.day).await;
            return Err(refusal);
        }
    }

    Ok(allowance)
}

/// Returns a reserved generation. Only for calls the AI provider didn't bill.
pub async fn refund<S: UsageStore>(store: &S, owner: &str, allowance: &Allowance) {
    if allowance.limit.is_none() {
        return;
    }
    give_back(store, owner, &allowance.day).await;
    if allowance.tier == Tier::Free {
        give_back(store, EVERYONE, &allowance.day).await;
    }
}

/// A failed give-back costs the user one generation, so it is logged, not returned.
async fn give_back<S: UsageStore>(store: &S, owner: &str, day: &str) {
    if let Err(e) = store.give_back(owner, day).await {
        warn!("Could not return a generation: {}", e);
    }
}

pub fn refusal_response(refusal: &Refusal, now: DateTime<Utc>) -> Response<Body> {
    let wait = |until: DateTime<Utc>| (until - now).num_seconds().max(1).to_string();
    let response = Response::builder().header("content-type", "application/json");

    let (response, body) = match refusal {
        Refusal::DailyLimit(allowance) => (
            response
                .status(429)
                .header("retry-after", wait(allowance.resets_at))
                .header("x-ratelimit-limit", allowance.limit.unwrap_or_default().to_string())
                .header("x-ratelimit-remaining", "0")
                .header("x-ratelimit-reset", allowance.resets_at.timestamp().to_string()),
            json!({
                "error": "You've used all of today's prompt generations.",
                "code": "daily_limit_reached",
                "quota": allowance.to_json(),
            }),
        ),
        Refusal::AtCapacity { resets_at } => (
            response.status(503).header("retry-after", wait(*resets_at)),
            json!({
                "error": "Prompt generation is full for today.",
                "code": "at_capacity",
                "quota": { "resets_at": resets_at.to_rfc3339_opts(SecondsFormat::Secs, true) },
            }),
        ),
        Refusal::Unavailable(_) => (
            response.status(503),
            json!({
                "error": "Prompt generation is temporarily unavailable.",
                "code": "quota_unavailable",
            }),
        ),
    };

    response
        .body(Body::Text(body.to_string()))
        .expect("static headers are valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{DateTime, TimeZone, Utc};
    use journal_common::lambda_http::Body;
    use journal_common::serde_json::{self, Value};
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Fake {
        plans: HashMap<String, &'static str>,
        used: Mutex<HashMap<(String, String), u32>>,
        down: bool,
    }

    impl Fake {
        fn with_plan(owner: &str, plan: &'static str) -> Self {
            Fake { plans: HashMap::from([(owner.to_string(), plan)]), ..Default::default() }
        }

        fn used(&self, owner: &str) -> u32 {
            let used = self.used.lock().unwrap();
            used.iter().filter(|((o, _), _)| o == owner).map(|(_, n)| n).sum()
        }
    }

    impl UsageStore for Fake {
        async fn tier(&self, owner: &str) -> Result<Tier, String> {
            if self.down {
                return Err("table unreachable".into());
            }
            Ok(Tier::from_name(self.plans.get(owner).copied()))
        }

        async fn take(&self, owner: &str, day: &str, limit: u32, _expires_at: i64) -> Result<Option<u32>, String> {
            let mut used = self.used.lock().unwrap();
            let count = used.entry((owner.into(), day.into())).or_default();
            if *count >= limit {
                return Ok(None);
            }
            *count += 1;
            Ok(Some(*count))
        }

        async fn give_back(&self, owner: &str, day: &str) -> Result<(), String> {
            if let Some(count) = self.used.lock().unwrap().get_mut(&(owner.into(), day.into())) {
                *count = count.saturating_sub(1);
            }
            Ok(())
        }
    }

    fn noon() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0).unwrap()
    }

    fn midnight() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 11, 0, 0, 0).unwrap()
    }

    #[tokio::test]
    async fn free_users_get_five_a_day_then_wait_for_utc_midnight() {
        let store = Fake::default();
        for left in (0..5).rev() {
            let allowance = reserve(&store, "t#alice", false, 500, noon()).await.unwrap();
            assert_eq!(allowance.remaining, Some(left));
            assert_eq!(allowance.resets_at, midnight());
        }
        match reserve(&store, "t#alice", false, 500, noon()).await {
            Err(Refusal::DailyLimit(a)) => assert_eq!((a.limit, a.remaining), (Some(5), Some(0))),
            other => panic!("expected the daily limit, got {other:?}"),
        }
        // Another user is unaffected, and the next day starts fresh.
        assert!(reserve(&store, "t#bob", false, 500, noon()).await.is_ok());
        assert!(reserve(&store, "t#alice", false, 500, midnight()).await.is_ok());
    }

    #[tokio::test]
    async fn plans_raise_the_cap() {
        for (plan, limit) in [("plus", Some(25)), ("pro", Some(100)), ("unlimited", None), ("typo", Some(5))] {
            let store = Fake::with_plan("t#alice", plan);
            let allowance = reserve(&store, "t#alice", false, 500, noon()).await.unwrap();
            assert_eq!(allowance.limit, limit, "{plan}");
        }
    }

    #[tokio::test]
    async fn admins_are_not_capped() {
        let store = Fake::default();
        for _ in 0..20 {
            assert_eq!(reserve(&store, "t#root", true, 1, noon()).await.unwrap().limit, None);
        }
    }

    #[tokio::test]
    async fn global_ceiling_stops_free_users_without_spending_their_allowance() {
        let store = Fake::default();
        reserve(&store, "t#alice", false, 1, noon()).await.unwrap();
        assert!(matches!(
            reserve(&store, "t#bob", false, 1, noon()).await,
            Err(Refusal::AtCapacity { .. })
        ));
        assert_eq!(store.used("t#bob"), 0);
    }

    #[tokio::test]
    async fn paying_users_are_not_blocked_by_the_free_ceiling() {
        let store = Fake::with_plan("t#carol", "plus");
        reserve(&store, "t#alice", false, 1, noon()).await.unwrap();
        assert!(reserve(&store, "t#carol", false, 1, noon()).await.is_ok());
    }

    #[tokio::test]
    async fn an_unbilled_failure_is_given_back() {
        let store = Fake::default();
        let allowance = reserve(&store, "t#alice", false, 500, noon()).await.unwrap();
        refund(&store, "t#alice", &allowance).await;
        assert_eq!(store.used("t#alice"), 0);
        assert_eq!(store.used("global"), 0);
    }

    #[tokio::test]
    async fn refuses_when_usage_cannot_be_checked() {
        let store = Fake { down: true, ..Default::default() };
        assert!(matches!(
            reserve(&store, "t#alice", false, 500, noon()).await,
            Err(Refusal::Unavailable(_))
        ));
    }

    #[tokio::test]
    async fn the_daily_limit_is_a_429_that_says_when_to_come_back() {
        let store = Fake::default();
        for _ in 0..5 {
            reserve(&store, "t#alice", false, 500, noon()).await.unwrap();
        }
        let refusal = reserve(&store, "t#alice", false, 500, noon()).await.unwrap_err();

        let response = refusal_response(&refusal, noon());

        assert_eq!(response.status(), 429);
        assert_eq!(response.headers()["retry-after"], "43200");
        assert_eq!(response.headers()["x-ratelimit-limit"], "5");
        assert_eq!(response.headers()["x-ratelimit-remaining"], "0");
        let Body::Text(text) = response.body() else { panic!("text body") };
        let body: Value = serde_json::from_str(text).unwrap();
        assert_eq!(body["code"], "daily_limit_reached");
        assert_eq!(body["quota"]["resets_at"], "2026-12-11T00:00:00Z");
    }

    #[test]
    fn capacity_and_outages_are_503_without_internal_detail() {
        let full = refusal_response(&Refusal::AtCapacity { resets_at: midnight() }, noon());
        assert_eq!(full.status(), 503);
        assert_eq!(full.headers()["retry-after"], "43200");
        let Body::Text(text) = full.body() else { panic!("text body") };
        let body: Value = serde_json::from_str(text).unwrap();
        assert_eq!(body["quota"]["resets_at"], "2026-12-11T00:00:00Z");

        let down = refusal_response(&Refusal::Unavailable("table arn:secret".into()), noon());
        assert_eq!(down.status(), 503);
        let Body::Text(text) = down.body() else { panic!("text body") };
        assert!(!text.contains("arn:secret"));
    }
}
