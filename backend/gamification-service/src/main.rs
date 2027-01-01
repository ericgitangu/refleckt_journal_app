use aws_lambda_events::apigw::{ApiGatewayProxyRequest, ApiGatewayProxyResponse};
use aws_lambda_events::eventbridge::EventBridgeEvent;
use aws_sdk_dynamodb::operation::transact_write_items::TransactWriteItemsError;
use aws_sdk_dynamodb::types::{AttributeValue, Put, TransactWriteItem};
use journal_common::{
    chrono, error_response, extract_tenant_context, gamification::*, get_dynamo_client,
    json_response, lambda_runtime::{self, service_fn, Error, LambdaEvent}, serde_json, tracing,
    tracing_subscriber, uuid, JournalError, JwtClaims,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .without_time()
        .init();

    lambda_runtime::run(service_fn(handler)).await
}

async fn handler(event: LambdaEvent<serde_json::Value>) -> Result<ApiGatewayProxyResponse, Error> {
    let (payload, _context) = event.into_parts();

    // Try to parse as HTTP request first
    if let Ok(http_event) = serde_json::from_value::<ApiGatewayProxyRequest>(payload.clone()) {
        return handle_http_request(http_event).await;
    }

    // Otherwise try EventBridge
    if let Ok(eb_event) = serde_json::from_value::<EventBridgeEvent<serde_json::Value>>(payload) {
        return handle_eventbridge_event(eb_event).await;
    }

    Ok(error_response(
        400,
        &JournalError::ValidationError("Unknown event type".into()),
    ))
}

async fn handle_http_request(
    event: ApiGatewayProxyRequest,
) -> Result<ApiGatewayProxyResponse, Error> {
    let path = event.path.clone().unwrap_or_default();
    let method = event.http_method.as_str();

    tracing::info!("HTTP Request: {} {}", method, path);

    // Extract tenant context
    let claims = match extract_tenant_context(&event.headers).await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Auth error: {:?}", e);
            return Ok(error_response(401, &e));
        }
    };

    match (method, path.as_str()) {
        ("GET", p) if p.ends_with("/stats") => get_stats(&claims).await,
        ("GET", p) if p.ends_with("/transactions") => get_transactions(&claims, &event).await,
        ("GET", p) if p.ends_with("/achievements") => get_achievements(&claims).await,
        _ => Ok(error_response(
            404,
            &JournalError::NotFoundError("Route not found".into()),
        )),
    }
}

async fn handle_eventbridge_event(
    event: EventBridgeEvent<serde_json::Value>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let detail_type = event.detail_type.clone();
    tracing::info!("EventBridge event: {:?}", detail_type);

    match detail_type.as_str() {
        "EntryCreated" => process_entry_created(Some(event.detail)).await,
        "EntryUpdated" => process_entry_updated(Some(event.detail)).await,
        "EntryDeleted" => process_entry_deleted(Some(event.detail)).await,
        "AIInsightRequested" => process_ai_insight(Some(event.detail), event.id).await,
        "PromptUsed" => process_prompt_used(Some(event.detail), event.id).await,
        _ => {
            tracing::warn!("Unknown event type: {}", detail_type);
            Ok(json_response(200, &serde_json::json!({"status": "ignored"})))
        }
    }
}

/// GET /gamification/stats - Get user's gamification stats
async fn get_stats(claims: &JwtClaims) -> Result<ApiGatewayProxyResponse, Error> {
    let client = get_dynamo_client().await;
    let table = env::var("GAMIFICATION_TABLE").unwrap_or_else(|_| "GamificationTable".to_string());

    // Try to get existing stats
    let result = client
        .get_item()
        .table_name(&table)
        .key("pk", AttributeValue::S(format!("USER#{}", claims.sub)))
        .key("sk", AttributeValue::S("STATS".to_string()))
        .send()
        .await;

    match result {
        Ok(output) => {
            if let Some(item) = output.item {
                let stats = item_to_stats(item, &claims.sub, &claims.tenant_id);
                Ok(json_response(200, &stats))
            } else {
                // Return default stats for new user
                let mut stats = GamificationStats::default();
                stats.user_id = claims.sub.clone();
                stats.tenant_id = claims.tenant_id.clone();
                Ok(json_response(200, &stats))
            }
        }
        Err(e) => {
            tracing::error!("DynamoDB error: {:?}", e);
            Ok(error_response(
                500,
                &JournalError::DatabaseError(e.to_string()),
            ))
        }
    }
}

/// GET /gamification/transactions - Get recent point transactions
async fn get_transactions(
    claims: &JwtClaims,
    event: &ApiGatewayProxyRequest,
) -> Result<ApiGatewayProxyResponse, Error> {
    let client = get_dynamo_client().await;
    let table = env::var("GAMIFICATION_TABLE").unwrap_or_else(|_| "GamificationTable".to_string());

    let limit: i32 = event
        .query_string_parameters
        .first("limit")
        .and_then(|l| l.parse().ok())
        .unwrap_or(20);

    let result = client
        .query()
        .table_name(&table)
        .key_condition_expression("pk = :pk AND begins_with(sk, :sk_prefix)")
        .expression_attribute_values(":pk", AttributeValue::S(format!("USER#{}", claims.sub)))
        .expression_attribute_values(":sk_prefix", AttributeValue::S("TXN#".to_string()))
        .scan_index_forward(false) // Most recent first
        .limit(limit)
        .send()
        .await;

    match result {
        Ok(output) => {
            let transactions: Vec<PointTransaction> = output
                .items
                .unwrap_or_default()
                .into_iter()
                .filter_map(|item| item_to_transaction(item, &claims.sub, &claims.tenant_id))
                .collect();

            Ok(json_response(200, &transactions))
        }
        Err(e) => {
            tracing::error!("DynamoDB error: {:?}", e);
            Ok(error_response(
                500,
                &JournalError::DatabaseError(e.to_string()),
            ))
        }
    }
}

/// GET /gamification/achievements - Get all achievements with progress
async fn get_achievements(claims: &JwtClaims) -> Result<ApiGatewayProxyResponse, Error> {
    // Get stats to populate achievement progress
    let client = get_dynamo_client().await;
    let table = env::var("GAMIFICATION_TABLE").unwrap_or_else(|_| "GamificationTable".to_string());

    let result = client
        .get_item()
        .table_name(&table)
        .key("pk", AttributeValue::S(format!("USER#{}", claims.sub)))
        .key("sk", AttributeValue::S("STATS".to_string()))
        .send()
        .await;

    let stats = match result {
        Ok(output) => output
            .item
            .map(|item| item_to_stats(item, &claims.sub, &claims.tenant_id))
            .unwrap_or_else(|| {
                let mut s = GamificationStats::default();
                s.user_id = claims.sub.clone();
                s.tenant_id = claims.tenant_id.clone();
                s
            }),
        Err(_) => {
            let mut s = GamificationStats::default();
            s.user_id = claims.sub.clone();
            s.tenant_id = claims.tenant_id.clone();
            s
        }
    };

    Ok(json_response(200, &stats.achievements))
}

/// Process EntryCreated event - award points for new entry
async fn process_entry_created(
    detail: Option<serde_json::Value>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let detail = match detail {
        Some(d) => d,
        None => {
            return Ok(json_response(
                200,
                &serde_json::json!({"status": "no_detail"}),
            ))
        }
    };

    let entry: EntryEvent = match serde_json::from_value(detail) {
        Ok(e) => e,
        Err(e) => {
            tracing::error!("Failed to parse entry event: {:?}", e);
            return Ok(json_response(
                200,
                &serde_json::json!({"status": "parse_error"}),
            ));
        }
    };

    let client = get_dynamo_client().await;
    let table = env::var("GAMIFICATION_TABLE").unwrap_or_else(|_| "GamificationTable".to_string());

    // Get or create stats
    let mut stats = get_or_create_stats(&client, &table, &entry.user_id, &entry.tenant_id).await?;
    let previous_update = stats.updated_at.clone();

    let written_at = written_at(&entry.created_at);
    let points_earned = apply_entry(&mut stats, entry.word_count, written_at);

    // Save updated stats
    if !save_award(
        &client,
        &table,
        &stats,
        &previous_update,
        &format!("ENTRY#{}", entry.entry_id),
        "entry_created",
        points_earned,
        format!("Created entry with {} words", entry.word_count),
        written_at,
    )
    .await?
    {
        return Ok(json_response(200, &serde_json::json!({"status": "duplicate"})));
    }

    tracing::info!(
        "Awarded {} points to user {} for entry creation",
        points_earned,
        entry.user_id
    );

    Ok(json_response(
        200,
        &serde_json::json!({"status": "success", "points_awarded": points_earned}),
    ))
}

/// When the entry was written. Days and streaks follow this rather than the
/// time the event arrives, so a late or replayed event lands on the right day.
fn written_at(created_at: &str) -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::parse_from_rfc3339(created_at)
        .map(|at| at.with_timezone(&chrono::Utc))
        .unwrap_or_else(|e| {
            tracing::warn!("Unreadable entry time, using now: {}", e);
            chrono::Utc::now()
        })
}

/// Adds one entry to a user's stats and returns the points it earned.
fn apply_entry(
    stats: &mut GamificationStats,
    word_count: i64,
    written_at: chrono::DateTime<chrono::Utc>,
) -> i64 {
    // Calculate points to award
    let mut points_earned = POINTS_ENTRY_CREATED;
    let word_bonus = calculate_word_bonus(word_count);
    points_earned += word_bonus;

    // Check if first entry of day
    let today = written_at.format("%Y-%m-%d").to_string();
    // An older day arriving after a newer one still counts, but must not move
    // the streak or the last entry date backwards.
    let is_late = stats.last_entry_date.as_ref().is_some_and(|last| *last > today);
    let is_first_today = !is_late
        && stats
            .last_entry_date
            .as_ref()
            .map(|d| d != &today)
            .unwrap_or(true);

    if is_first_today {
        points_earned += POINTS_FIRST_ENTRY_OF_DAY;
    }

    // Update streak
    if let Some(last_date) = stats.last_entry_date.as_ref().filter(|_| !is_late) {
        let yesterday = (written_at - chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string();
        if last_date == &yesterday {
            stats.current_streak += 1;
            points_earned += POINTS_STREAK_CONTINUED;

            // Streak milestones
            if stats.current_streak == 7 {
                points_earned += POINTS_STREAK_7_DAYS;
            } else if stats.current_streak == 30 {
                points_earned += POINTS_STREAK_30_DAYS;
            }
        } else if last_date != &today {
            stats.current_streak = 1;
        }
    } else if !is_late {
        stats.current_streak = 1;
    }

    // Update stats
    stats.points_balance += points_earned;
    stats.lifetime_points += points_earned;
    stats.total_entries += 1;
    stats.total_words += word_count;
    if !is_late {
        stats.last_entry_date = Some(today);
    }

    if stats.current_streak > stats.longest_streak {
        stats.longest_streak = stats.current_streak;
    }

    let (level, title) = get_level_from_points(stats.lifetime_points);
    stats.level = level;
    stats.level_title = title.to_string();
    stats.updated_at = chrono::Utc::now().to_rfc3339();

    // Check and update achievements
    update_achievements(stats);

    points_earned
}

/// Process EntryUpdated event
async fn process_entry_updated(
    _detail: Option<serde_json::Value>,
) -> Result<ApiGatewayProxyResponse, Error> {
    // For updates, we don't award additional points - just acknowledge
    tracing::info!("Entry updated event received");
    Ok(json_response(
        200,
        &serde_json::json!({"status": "acknowledged"}),
    ))
}

/// Process EntryDeleted event
async fn process_entry_deleted(
    _detail: Option<serde_json::Value>,
) -> Result<ApiGatewayProxyResponse, Error> {
    // For deletes, we might want to adjust stats but not deduct points
    tracing::info!("Entry deleted event received");
    Ok(json_response(
        200,
        &serde_json::json!({"status": "acknowledged"}),
    ))
}

/// Process AI insight request
async fn process_ai_insight(
    detail: Option<serde_json::Value>,
    event_id: Option<String>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let detail = match detail {
        Some(d) => d,
        None => {
            return Ok(json_response(
                200,
                &serde_json::json!({"status": "no_detail"}),
            ))
        }
    };

    #[derive(Deserialize)]
    struct InsightEvent {
        user_id: String,
        tenant_id: String,
    }

    let event: InsightEvent = match serde_json::from_value(detail) {
        Ok(e) => e,
        Err(_) => {
            return Ok(json_response(
                200,
                &serde_json::json!({"status": "parse_error"}),
            ))
        }
    };

    let client = get_dynamo_client().await;
    let table = env::var("GAMIFICATION_TABLE").unwrap_or_else(|_| "GamificationTable".to_string());

    let mut stats = get_or_create_stats(&client, &table, &event.user_id, &event.tenant_id).await?;
    let previous_update = stats.updated_at.clone();

    stats.points_balance += POINTS_AI_INSIGHTS;
    stats.lifetime_points += POINTS_AI_INSIGHTS;
    stats.insights_requested += 1;
    stats.updated_at = chrono::Utc::now().to_rfc3339();

    update_achievements(&mut stats);
    if !save_award(
        &client,
        &table,
        &stats,
        &previous_update,
        &format!("EVENT#{}", event_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string())),
        "ai_insight",
        POINTS_AI_INSIGHTS,
        "Requested AI insight".to_string(),
        chrono::Utc::now(),
    )
    .await?
    {
        return Ok(json_response(200, &serde_json::json!({"status": "duplicate"})));
    }

    Ok(json_response(
        200,
        &serde_json::json!({"status": "success", "points_awarded": POINTS_AI_INSIGHTS}),
    ))
}

/// Process prompt used event
async fn process_prompt_used(
    detail: Option<serde_json::Value>,
    event_id: Option<String>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let detail = match detail {
        Some(d) => d,
        None => {
            return Ok(json_response(
                200,
                &serde_json::json!({"status": "no_detail"}),
            ))
        }
    };

    #[derive(Deserialize)]
    struct PromptEvent {
        user_id: String,
        tenant_id: String,
    }

    let event: PromptEvent = match serde_json::from_value(detail) {
        Ok(e) => e,
        Err(_) => {
            return Ok(json_response(
                200,
                &serde_json::json!({"status": "parse_error"}),
            ))
        }
    };

    let client = get_dynamo_client().await;
    let table = env::var("GAMIFICATION_TABLE").unwrap_or_else(|_| "GamificationTable".to_string());

    let mut stats = get_or_create_stats(&client, &table, &event.user_id, &event.tenant_id).await?;
    let previous_update = stats.updated_at.clone();

    stats.points_balance += POINTS_PROMPT_USED;
    stats.lifetime_points += POINTS_PROMPT_USED;
    stats.prompts_used += 1;
    stats.updated_at = chrono::Utc::now().to_rfc3339();

    update_achievements(&mut stats);
    if !save_award(
        &client,
        &table,
        &stats,
        &previous_update,
        &format!("EVENT#{}", event_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string())),
        "prompt_used",
        POINTS_PROMPT_USED,
        "Used writing prompt".to_string(),
        chrono::Utc::now(),
    )
    .await?
    {
        return Ok(json_response(200, &serde_json::json!({"status": "duplicate"})));
    }

    Ok(json_response(
        200,
        &serde_json::json!({"status": "success", "points_awarded": POINTS_PROMPT_USED}),
    ))
}

// Helper functions

async fn get_or_create_stats(
    client: &aws_sdk_dynamodb::Client,
    table: &str,
    user_id: &str,
    tenant_id: &str,
) -> Result<GamificationStats, Error> {
    let result = client
        .get_item()
        .table_name(table)
        .key("pk", AttributeValue::S(format!("USER#{}", user_id)))
        .key("sk", AttributeValue::S("STATS".to_string()))
        .send()
        .await;

    // A failed read is an error, not a new user: defaults would overwrite the totals.
    let output = result.map_err(|e| {
        tracing::error!("Failed to get stats: {:?}", e);
        Error::from(e.to_string())
    })?;

    Ok(match output.item {
        Some(item) => item_to_stats(item, user_id, tenant_id),
        None => {
            let mut stats = GamificationStats::default();
            stats.user_id = user_id.to_string();
            stats.tenant_id = tenant_id.to_string();
            stats
        }
    })
}

fn stats_item(stats: &GamificationStats) -> HashMap<String, AttributeValue> {
    let achievements_json = serde_json::to_string(&stats.achievements).unwrap_or_default();

    [
        ("pk", AttributeValue::S(format!("USER#{}", stats.user_id))),
        ("sk", AttributeValue::S("STATS".to_string())),
        ("tenant_id", AttributeValue::S(stats.tenant_id.clone())),
        ("points_balance", AttributeValue::N(stats.points_balance.to_string())),
        ("lifetime_points", AttributeValue::N(stats.lifetime_points.to_string())),
        ("level", AttributeValue::N(stats.level.to_string())),
        ("level_title", AttributeValue::S(stats.level_title.clone())),
        ("current_streak", AttributeValue::N(stats.current_streak.to_string())),
        ("longest_streak", AttributeValue::N(stats.longest_streak.to_string())),
        ("last_entry_date", stats
                .last_entry_date
                .as_ref()
                .map(|d| AttributeValue::S(d.clone()))
                .unwrap_or(AttributeValue::Null(true))),
        ("achievements", AttributeValue::S(achievements_json)),
        ("total_entries", AttributeValue::N(stats.total_entries.to_string())),
        ("total_words", AttributeValue::N(stats.total_words.to_string())),
        ("insights_requested", AttributeValue::N(stats.insights_requested.to_string())),
        ("prompts_used", AttributeValue::N(stats.prompts_used.to_string())),
        ("created_at", AttributeValue::S(stats.created_at.clone())),
        ("updated_at", AttributeValue::S(stats.updated_at.clone())),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_string(), value))
    .collect()
}

/// The three writes behind one award: a marker for the event, the new totals and
/// the history line.
#[allow(clippy::too_many_arguments)]
fn award_writes(
    table: &str,
    stats: &GamificationStats,
    previous_update: &str,
    event_key: &str,
    action: &str,
    points: i64,
    description: String,
    at: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<TransactWriteItem>, Error> {
    let pk = AttributeValue::S(format!("USER#{}", stats.user_id));

    let marker = Put::builder()
        .table_name(table)
        .item("pk", pk.clone())
        .item("sk", AttributeValue::S(format!("SEEN#{event_key}")))
        .condition_expression("attribute_not_exists(pk)")
        .build()?;

    // Totals are only replaced if nobody else changed them since they were read.
    let totals = Put::builder()
        .table_name(table)
        .set_item(Some(stats_item(stats)))
        .condition_expression("attribute_not_exists(pk) OR updated_at = :previous")
        .expression_attribute_values(":previous", AttributeValue::S(previous_update.to_string()))
        .build()?;

    let line = Put::builder()
        .table_name(table)
        .item("pk", pk)
        .item("sk", AttributeValue::S(format!("TXN#{}#{event_key}", at.to_rfc3339())))
        .item("txn_id", AttributeValue::S(uuid::Uuid::new_v4().to_string()))
        .item("tenant_id", AttributeValue::S(stats.tenant_id.clone()))
        .item("action", AttributeValue::S(action.to_string()))
        .item("points", AttributeValue::N(points.to_string()))
        .item("description", AttributeValue::S(description))
        .item("created_at", AttributeValue::S(at.to_rfc3339()))
        .build()?;

    Ok([marker, totals, line]
        .into_iter()
        .map(|put| TransactWriteItem::builder().put(put).build())
        .collect())
}

/// The marker is the first write, so its failed condition is the first reason.
fn already_counted(error: &TransactWriteItemsError) -> bool {
    matches!(error, TransactWriteItemsError::TransactionCanceledException(cancelled)
        if cancelled.cancellation_reasons().first().and_then(|r| r.code()) == Some("ConditionalCheckFailed"))
}

/// Writes an award in one transaction, so an event delivered twice counts once
/// and an award cannot be half written. Returns false for a repeated event.
#[allow(clippy::too_many_arguments)]
async fn save_award(
    client: &aws_sdk_dynamodb::Client,
    table: &str,
    stats: &GamificationStats,
    previous_update: &str,
    event_key: &str,
    action: &str,
    points: i64,
    description: String,
    at: chrono::DateTime<chrono::Utc>,
) -> Result<bool, Error> {
    let writes = award_writes(
        table, stats, previous_update, event_key, action, points, description, at,
    )?;

    match client.transact_write_items().set_transact_items(Some(writes)).send().await {
        Ok(_) => Ok(true),
        Err(e) => {
            let error = e.into_service_error();
            if already_counted(&error) {
                return Ok(false);
            }
            tracing::error!("Failed to save award: {:?}", error);
            Err(Error::from(error.to_string()))
        }
    }
}


fn item_to_stats(
    item: std::collections::HashMap<String, AttributeValue>,
    user_id: &str,
    tenant_id: &str,
) -> GamificationStats {
    let get_n = |key: &str| -> i64 {
        item.get(key)
            .and_then(|v| v.as_n().ok())
            .and_then(|n| n.parse().ok())
            .unwrap_or(0)
    };

    let get_i32 = |key: &str| -> i32 {
        item.get(key)
            .and_then(|v| v.as_n().ok())
            .and_then(|n| n.parse().ok())
            .unwrap_or(0)
    };

    let get_s = |key: &str| -> String {
        item.get(key)
            .and_then(|v| v.as_s().ok())
            .cloned()
            .unwrap_or_default()
    };

    let achievements: Vec<Achievement> = item
        .get("achievements")
        .and_then(|v| v.as_s().ok())
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_else(get_achievement_definitions);

    GamificationStats {
        user_id: user_id.to_string(),
        tenant_id: tenant_id.to_string(),
        points_balance: get_n("points_balance"),
        lifetime_points: get_n("lifetime_points"),
        level: get_i32("level").max(1),
        level_title: get_s("level_title"),
        current_streak: get_i32("current_streak"),
        longest_streak: get_i32("longest_streak"),
        last_entry_date: item
            .get("last_entry_date")
            .and_then(|v| v.as_s().ok())
            .cloned(),
        achievements,
        total_entries: get_i32("total_entries"),
        total_words: get_n("total_words"),
        insights_requested: get_i32("insights_requested"),
        prompts_used: get_i32("prompts_used"),
        created_at: get_s("created_at"),
        updated_at: get_s("updated_at"),
    }
}

fn item_to_transaction(
    item: std::collections::HashMap<String, AttributeValue>,
    user_id: &str,
    tenant_id: &str,
) -> Option<PointTransaction> {
    let get_s = |key: &str| -> Option<String> {
        item.get(key).and_then(|v| v.as_s().ok()).cloned()
    };

    let get_n = |key: &str| -> i64 {
        item.get(key)
            .and_then(|v| v.as_n().ok())
            .and_then(|n| n.parse().ok())
            .unwrap_or(0)
    };

    Some(PointTransaction {
        id: get_s("txn_id")?,
        user_id: user_id.to_string(),
        tenant_id: tenant_id.to_string(),
        action: get_s("action")?,
        points: get_n("points"),
        description: get_s("description").unwrap_or_default(),
        created_at: get_s("created_at")?,
        metadata: None,
    })
}

fn update_achievements(stats: &mut GamificationStats) {
    let now = chrono::Utc::now().to_rfc3339();

    for achievement in &mut stats.achievements {
        if achievement.unlocked {
            continue;
        }

        let progress = match achievement.id.as_str() {
            "first_entry" => stats.total_entries,
            "streak_3" | "streak_7" | "streak_30" | "streak_100" => stats.current_streak,
            "entries_10" | "entries_50" | "entries_100" => stats.total_entries,
            "words_500" | "words_1000" => stats.total_words as i32,
            "insights_5" | "insights_20" => stats.insights_requested,
            "prompts_10" => stats.prompts_used,
            "level_5" => stats.level,
            _ => 0,
        };

        achievement.progress = Some(progress);

        if progress >= achievement.requirement {
            achievement.unlocked = true;
            achievement.unlocked_at = Some(now.clone());
            // Add achievement points
            stats.points_balance += achievement.points as i64;
            stats.lifetime_points += achievement.points as i64;
            tracing::info!("Achievement unlocked: {}", achievement.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{already_counted, award_writes, AttributeValue, TransactWriteItemsError};
    use aws_sdk_dynamodb::types::{error::TransactionCanceledException, CancellationReason};
    use super::{apply_entry, written_at};
    use journal_common::gamification::{
        entry_created_detail, EntryEvent, GamificationStats, PointTransaction, POINTS_ENTRY_CREATED,
    };
    use journal_common::serde_json;

    fn published_detail() -> serde_json::Value {
        let entry = EntryEvent {
            entry_id: "entry-1".into(),
            user_id: "user-1".into(),
            tenant_id: "default".into(),
            word_count: 120,
            created_at: "2027-01-01T10:00:00+00:00".into(),
        };
        entry_created_detail(&entry, "A title", "Some words")
    }

    #[test]
    fn rewards_can_read_what_the_entry_service_publishes() {
        let read: EntryEvent = serde_json::from_value(published_detail()).expect("rewards parse");
        assert_eq!(read.entry_id, "entry-1");
        assert_eq!(read.word_count, 120);
    }

    #[test]
    fn the_event_keeps_the_fields_ai_analysis_reads() {
        let detail = published_detail();
        for field in ["entry_id", "tenant_id", "user_id", "title", "content"] {
            assert!(detail[field].is_string(), "missing {field}");
        }
    }

    #[test]
    fn streaks_and_totals_follow_when_entries_were_written() {
        let mut stats = GamificationStats::default();
        for day in ["2026-12-01", "2026-12-02", "2026-12-03", "2026-12-03", "2026-12-07"] {
            apply_entry(&mut stats, 120, written_at(&format!("{day}T09:00:00+00:00")));
        }
        assert_eq!(stats.total_entries, 5);
        assert_eq!(stats.longest_streak, 3);
        assert_eq!(stats.current_streak, 1);
        assert_eq!(stats.last_entry_date.as_deref(), Some("2026-12-07"));
    }

    #[test]
    fn a_late_event_counts_without_moving_the_streak() {
        let mut stats = GamificationStats::default();
        let on = |day: &str| written_at(&format!("{day}T09:00:00+00:00"));
        apply_entry(&mut stats, 10, on("2026-12-06"));
        apply_entry(&mut stats, 10, on("2026-12-07"));
        let late = apply_entry(&mut stats, 10, on("2026-12-03"));
        assert_eq!(late, POINTS_ENTRY_CREATED, "no first-of-day or streak bonus");
        assert_eq!(stats.last_entry_date.as_deref(), Some("2026-12-07"));
        apply_entry(&mut stats, 10, on("2026-12-08"));
        assert_eq!(stats.current_streak, 3);
        assert_eq!(stats.total_entries, 4);
    }

    #[test]
    fn an_award_is_written_once_and_only_over_the_totals_it_was_worked_from() {
        let stats = GamificationStats { user_id: "u".into(), ..Default::default() };
        let writes = award_writes(
            "t", &stats, "before", "ENTRY#e1", "entry_created", 10, "d".into(), written_at("2026-12-06T09:00:00+00:00"),
        )
        .unwrap();
        let puts: Vec<_> = writes.iter().map(|w| w.put().unwrap()).collect();
        assert_eq!(puts.len(), 3);
        assert_eq!(puts[0].item()["sk"], AttributeValue::S("SEEN#ENTRY#e1".into()));
        assert_eq!(puts[0].condition_expression(), Some("attribute_not_exists(pk)"));
        assert_eq!(puts[1].item()["sk"], AttributeValue::S("STATS".into()));
        assert_eq!(puts[1].expression_attribute_values().unwrap()[":previous"], AttributeValue::S("before".into()));
        assert!(puts[2].item()["sk"].as_s().unwrap().starts_with("TXN#2026-12-06"));
    }

    #[test]
    fn only_a_repeated_event_counts_as_already_awarded() {
        let cancelled = |first: &str, second: &str| {
            let reason = |code: &str| CancellationReason::builder().code(code).build();
            TransactWriteItemsError::TransactionCanceledException(
                TransactionCanceledException::builder()
                    .cancellation_reasons(reason(first))
                    .cancellation_reasons(reason(second))
                    .build(),
            )
        };
        assert!(already_counted(&cancelled("ConditionalCheckFailed", "None")));
        assert!(!already_counted(&cancelled("None", "ConditionalCheckFailed")), "stale totals must retry");
    }

    #[test]
    fn replies_use_the_field_names_the_web_app_reads() {
        let stats = serde_json::to_value(GamificationStats::default()).unwrap();
        assert!(stats["points_balance"].is_number(), "{stats}");
        let transaction = serde_json::to_value(PointTransaction {
            id: "t".into(),
            user_id: "user-1".into(),
            tenant_id: "default".into(),
            action: "entry_created".into(),
            points: 10,
            description: "d".into(),
            created_at: "2027-01-01T10:00:00+00:00".into(),
            metadata: None,
        })
        .unwrap();
        assert!(transaction["created_at"].is_string(), "{transaction}");
    }
}
