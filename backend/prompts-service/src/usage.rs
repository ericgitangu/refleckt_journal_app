//! The usage table: one counter per owner per day, and an optional plan row.
//!
//! Key: `owner` (hash) and `item` (range). `item` is `GEN#<date>` for a counter
//! or `PLAN` for a plan, whose `tier` attribute is `plus`, `pro` or `unlimited`.
//! Nothing in the app writes plan rows yet.

use aws_sdk_dynamodb::types::AttributeValue;
use aws_sdk_dynamodb::Client;

use crate::quota::{Tier, UsageStore};

pub struct DynamoUsage {
    pub client: Client,
    pub table: String,
}

fn counter(day: &str) -> AttributeValue {
    AttributeValue::S(format!("GEN#{day}"))
}

impl UsageStore for DynamoUsage {
    async fn tier(&self, owner: &str) -> Result<Tier, String> {
        let reply = self
            .client
            .get_item()
            .table_name(&self.table)
            .key("owner", AttributeValue::S(owner.to_string()))
            .key("item", AttributeValue::S("PLAN".to_string()))
            .send()
            .await
            .map_err(|e| format!("could not read the plan: {e:?}"))?;

        let name = reply
            .item()
            .and_then(|item| item.get("tier"))
            .and_then(|value| value.as_s().ok());
        Ok(Tier::from_name(name.map(String::as_str)))
    }

    async fn take(&self, owner: &str, day: &str, limit: u32, expires_at: i64) -> Result<Option<u32>, String> {
        if limit == 0 {
            return Ok(None);
        }
        // The condition and the increment are one write, so concurrent requests
        // can't both take the last generation.
        let result = self
            .client
            .update_item()
            .table_name(&self.table)
            .key("owner", AttributeValue::S(owner.to_string()))
            .key("item", counter(day))
            .update_expression("SET expires_at = :expires ADD #used :one")
            .condition_expression("attribute_not_exists(#used) OR #used < :limit")
            .expression_attribute_names("#used", "used")
            .expression_attribute_values(":one", AttributeValue::N("1".to_string()))
            .expression_attribute_values(":limit", AttributeValue::N(limit.to_string()))
            .expression_attribute_values(":expires", AttributeValue::N(expires_at.to_string()))
            .return_values(aws_sdk_dynamodb::types::ReturnValue::UpdatedNew)
            .send()
            .await;

        match result {
            Ok(reply) => reply
                .attributes()
                .and_then(|attributes| attributes.get("used"))
                .and_then(|value| value.as_n().ok())
                .and_then(|n| n.parse().ok())
                .map(Some)
                .ok_or_else(|| "counter update returned no total".to_string()),
            Err(e) if e.as_service_error().is_some_and(|e| e.is_conditional_check_failed_exception()) => {
                Ok(None)
            }
            Err(e) => Err(format!("could not update the counter: {e:?}")),
        }
    }

    async fn give_back(&self, owner: &str, day: &str) -> Result<(), String> {
        self.client
            .update_item()
            .table_name(&self.table)
            .key("owner", AttributeValue::S(owner.to_string()))
            .key("item", counter(day))
            .update_expression("ADD #used :minus_one")
            .condition_expression("#used > :zero")
            .expression_attribute_names("#used", "used")
            .expression_attribute_values(":minus_one", AttributeValue::N("-1".to_string()))
            .expression_attribute_values(":zero", AttributeValue::N("0".to_string()))
            .send()
            .await
            .map(|_| ())
            .map_err(|e| format!("could not return a generation: {e:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the real expressions against a real table:
    /// `USAGE_TABLE=reflekt-usage-dev cargo test -- --ignored`
    #[tokio::test]
    #[ignore = "needs AWS credentials and a deployed usage table"]
    async fn counts_to_the_limit_against_dynamodb() {
        let store = DynamoUsage {
            client: journal_common::get_dynamo_client().await,
            table: std::env::var("USAGE_TABLE").expect("USAGE_TABLE"),
        };
        let owner = format!("test#{}", uuid::Uuid::new_v4());
        let day = "2000-01-01";
        let expires = chrono::Utc::now().timestamp() + 3600;

        assert_eq!(store.tier(&owner).await.unwrap(), Tier::Free);
        // Ten requests at once: exactly three may succeed.
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..10 {
            let store = DynamoUsage { client: store.client.clone(), table: store.table.clone() };
            let owner = owner.clone();
            tasks.spawn(async move { store.take(&owner, day, 3, expires).await.unwrap() });
        }
        let mut granted = 0;
        while let Some(result) = tasks.join_next().await {
            granted += usize::from(result.unwrap().is_some());
        }
        assert_eq!(granted, 3);

        store.give_back(&owner, day).await.unwrap();
        assert_eq!(store.take(&owner, day, 3, expires).await.unwrap(), Some(3));
        assert_eq!(store.take(&owner, day, 3, expires).await.unwrap(), None);

        store
            .client
            .delete_item()
            .table_name(&store.table)
            .key("owner", AttributeValue::S(owner))
            .key("item", counter(day))
            .send()
            .await
            .unwrap();
    }
}
