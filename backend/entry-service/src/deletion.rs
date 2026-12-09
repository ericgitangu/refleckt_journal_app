//! Deleting an entry together with the AI insights made from it.

use aws_sdk_dynamodb::error::DisplayErrorContext;
use aws_sdk_dynamodb::types::{AttributeValue, Delete, TransactWriteItem};
use aws_sdk_dynamodb::Client;

/// Delete the entry and its insights in one transaction, so neither can be left
/// behind without the other. Fails without deleting anything if `user_id` does
/// not own the entry.
pub async fn delete_entry_and_insights(
    client: &Client,
    entries_table: &str,
    insights_table: &str,
    entry_id: &str,
    tenant_id: &str,
    user_id: &str,
) -> Result<(), String> {
    let entry = Delete::builder()
        .table_name(entries_table)
        .key("id", AttributeValue::S(entry_id.to_string()))
        .key("tenant_id", AttributeValue::S(tenant_id.to_string()))
        .condition_expression("user_id = :user")
        .expression_attribute_values(":user", AttributeValue::S(user_id.to_string()))
        .build()
        .map_err(|e| e.to_string())?;

    // Deleting an insight that was never created is not an error.
    let insights = Delete::builder()
        .table_name(insights_table)
        .key("entry_id", AttributeValue::S(entry_id.to_string()))
        .key("tenant_id", AttributeValue::S(tenant_id.to_string()))
        .build()
        .map_err(|e| e.to_string())?;

    client
        .transact_write_items()
        .transact_items(TransactWriteItem::builder().delete(entry).build())
        .transact_items(TransactWriteItem::builder().delete(insights).build())
        .send()
        .await
        .map(|_| ())
        .map_err(|e| DisplayErrorContext(&e).to_string())
}

/// `DYNAMODB_LOCAL_URL=http://127.0.0.1:8765 cargo test -- --ignored`
#[cfg(test)]
mod tests {
    use super::*;
    use aws_sdk_dynamodb::config::{BehaviorVersion, Builder, Credentials, Region};
    use aws_sdk_dynamodb::types::{
        AttributeDefinition, BillingMode, KeySchemaElement, KeyType, ScalarAttributeType,
    };

    fn local_client() -> Client {
        let url = std::env::var("DYNAMODB_LOCAL_URL").expect("DYNAMODB_LOCAL_URL");
        assert!(
            url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:"),
            "refusing to run against a non-local endpoint"
        );
        Client::from_conf(
            Builder::new()
                .behavior_version(BehaviorVersion::latest())
                .region(Region::new("us-east-1"))
                .endpoint_url(url)
                .credentials_provider(Credentials::new("local", "local", None, None, "test"))
                .build(),
        )
    }

    async fn create_table(client: &Client, table: &str, hash: &str) {
        let mut request = client
            .create_table()
            .table_name(table)
            .billing_mode(BillingMode::PayPerRequest);
        for (name, kind) in [(hash, KeyType::Hash), ("tenant_id", KeyType::Range)] {
            request = request
                .key_schema(
                    KeySchemaElement::builder()
                        .attribute_name(name)
                        .key_type(kind)
                        .build()
                        .unwrap(),
                )
                .attribute_definitions(
                    AttributeDefinition::builder()
                        .attribute_name(name)
                        .attribute_type(ScalarAttributeType::S)
                        .build()
                        .unwrap(),
                );
        }
        request.send().await.unwrap();
    }

    async fn put(client: &Client, table: &str, hash: &str, id: &str, user: &str) {
        client
            .put_item()
            .table_name(table)
            .item(hash, AttributeValue::S(id.into()))
            .item("tenant_id", AttributeValue::S("default".into()))
            .item("user_id", AttributeValue::S(user.into()))
            .send()
            .await
            .unwrap();
    }

    async fn ids(client: &Client, table: &str, hash: &str) -> Vec<String> {
        let output = client
            .scan()
            .table_name(table)
            .consistent_read(true)
            .send()
            .await
            .unwrap();
        let mut ids: Vec<String> = output
            .items()
            .iter()
            .map(|item| item[hash].as_s().unwrap().clone())
            .collect();
        ids.sort();
        ids
    }

    #[tokio::test]
    #[ignore = "needs DynamoDB Local"]
    async fn deletes_an_entry_with_its_insights_and_only_for_its_owner() {
        let client = local_client();
        let run = journal_common::uuid::Uuid::new_v4();
        let (entries, insights) = (format!("entries-{run}"), format!("insights-{run}"));
        create_table(&client, &entries, "id").await;
        create_table(&client, &insights, "entry_id").await;
        for (id, user) in [("a1", "alice"), ("a2", "alice"), ("b1", "bob")] {
            put(&client, &entries, "id", id, user).await;
            put(&client, &insights, "entry_id", id, user).await;
        }

        let stolen =
            delete_entry_and_insights(&client, &entries, &insights, "b1", "default", "alice").await;
        assert!(stolen.is_err());
        assert_eq!(ids(&client, &entries, "id").await, ["a1", "a2", "b1"]);
        assert_eq!(
            ids(&client, &insights, "entry_id").await,
            ["a1", "a2", "b1"]
        );

        delete_entry_and_insights(&client, &entries, &insights, "a1", "default", "alice")
            .await
            .unwrap();
        assert_eq!(ids(&client, &entries, "id").await, ["a2", "b1"]);
        assert_eq!(ids(&client, &insights, "entry_id").await, ["a2", "b1"]);

        for table in [&entries, &insights] {
            client
                .delete_table()
                .table_name(table)
                .send()
                .await
                .unwrap();
        }
    }
}
