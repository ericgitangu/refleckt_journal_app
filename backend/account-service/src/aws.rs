//! DynamoDB and Cognito implementations of the erasure traits.

use crate::erase::{IdentityProvider, Key, Owner, Page, Store, StoreResult, UserData};
use aws_sdk_cognitoidentityprovider::Client as CognitoClient;
use journal_common::aws_sdk_dynamodb::error::DisplayErrorContext;
use journal_common::aws_sdk_dynamodb::types::AttributeValue;
use journal_common::aws_sdk_dynamodb::Client;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Tables {
    pub entries: String,
    pub insights: String,
    pub categories: String,
    pub settings: String,
    pub gamification: String,
}

impl Tables {
    /// Fails rather than falling back to a default name: erasing from the wrong
    /// table would report success while leaving the data in place.
    pub fn from_env() -> Result<Self, String> {
        let var = |name: &str| {
            std::env::var(name)
                .ok()
                .filter(|v| !v.is_empty())
                .ok_or_else(|| format!("{name} is not set"))
        };
        Ok(Self {
            entries: var("ENTRIES_TABLE")?,
            insights: var("INSIGHTS_TABLE")?,
            categories: var("CATEGORIES_TABLE")?,
            settings: var("SETTINGS_TABLE")?,
            gamification: var("GAMIFICATION_TABLE")?,
        })
    }

    pub fn name(&self, store: Store) -> &str {
        match store {
            Store::Entries => &self.entries,
            Store::Insights => &self.insights,
            Store::Categories => &self.categories,
            Store::Settings => &self.settings,
            Store::Gamification => &self.gamification,
        }
    }
}

pub struct DynamoData {
    pub client: Client,
    pub tables: Tables,
    /// Items per query. `None` lets DynamoDB decide; tests force small pages.
    pub page_size: Option<i32>,
}

impl UserData for DynamoData {
    type Cursor = HashMap<String, AttributeValue>;

    async fn list(
        &self,
        store: Store,
        owner: &Owner,
        cursor: Option<Self::Cursor>,
    ) -> StoreResult<Page<Self::Cursor>> {
        let query = self
            .client
            .query()
            .table_name(self.tables.name(store))
            .set_limit(self.page_size)
            .set_exclusive_start_key(cursor);

        let query = match store {
            Store::Entries | Store::Insights | Store::Categories => query
                .index_name("UserIndex")
                .key_condition_expression("tenant_id = :tenant AND user_id = :user")
                .expression_attribute_values(":tenant", AttributeValue::S(owner.tenant_id.clone()))
                .expression_attribute_values(":user", AttributeValue::S(owner.user_id.clone())),
            Store::Settings => query
                .consistent_read(true)
                .key_condition_expression("tenant_id = :tenant AND user_id = :user")
                .expression_attribute_values(":tenant", AttributeValue::S(owner.tenant_id.clone()))
                .expression_attribute_values(":user", AttributeValue::S(owner.user_id.clone())),
            Store::Gamification => query
                .consistent_read(true)
                .key_condition_expression("pk = :pk")
                .expression_attribute_values(
                    ":pk",
                    AttributeValue::S(format!("USER#{}", owner.user_id)),
                ),
        };

        let output = query
            .send()
            .await
            .map_err(|e| format!("query failed: {}", DisplayErrorContext(&e)))?;

        let keys = output
            .items()
            .iter()
            .map(|item| {
                store
                    .key_names()
                    .into_iter()
                    .map(|name| match item.get(name) {
                        Some(AttributeValue::S(value)) => Ok((name, value.clone())),
                        _ => Err(format!("item is missing key attribute {name}")),
                    })
                    .collect::<StoreResult<Key>>()
            })
            .collect::<StoreResult<Vec<_>>>()?;

        Ok(Page {
            keys,
            next: output.last_evaluated_key,
        })
    }

    async fn delete(&self, store: Store, key: &Key) -> StoreResult<()> {
        let key = key
            .iter()
            .map(|(name, value)| (name.to_string(), AttributeValue::S(value.clone())))
            .collect();

        self.client
            .delete_item()
            .table_name(self.tables.name(store))
            .set_key(Some(key))
            .send()
            .await
            .map(|_| ())
            .map_err(|e| format!("delete failed: {}", DisplayErrorContext(&e)))
    }
}

/// Cognito is optional: Google sign-in creates no record on our side.
pub struct Cognito {
    pub pool: Option<(CognitoClient, String)>,
}

impl IdentityProvider for Cognito {
    async fn delete_user(&self, user_id: &str) -> StoreResult<()> {
        let Some((client, pool_id)) = &self.pool else {
            return Ok(());
        };
        // The id is interpolated into a filter string, so refuse quoting.
        if user_id.contains(['"', '\\']) {
            return Err("user id contains characters not allowed in a filter".into());
        }

        let found = client
            .list_users()
            .user_pool_id(pool_id)
            .filter(format!("sub = \"{user_id}\""))
            .send()
            .await
            .map_err(|e| format!("user lookup failed: {}", DisplayErrorContext(&e)))?;

        for username in found.users().iter().filter_map(|u| u.username()) {
            let result = client
                .admin_delete_user()
                .user_pool_id(pool_id)
                .username(username)
                .send()
                .await;
            if let Err(e) = result {
                let already_gone = e
                    .as_service_error()
                    .is_some_and(|s| s.is_user_not_found_exception());
                if !already_gone {
                    return Err(format!("user removal failed: {}", DisplayErrorContext(&e)));
                }
            }
        }
        Ok(())
    }
}

/// Runs the real adapter against DynamoDB Local:
///
/// ```sh
/// DYNAMODB_LOCAL_URL=http://127.0.0.1:8765 cargo test -- --ignored
/// ```
///
/// The endpoint must be local and the credentials are dummies, so this cannot
/// touch a real AWS account.
#[cfg(test)]
mod local_tests {
    use super::*;
    use crate::erase::{erase_account, fake};
    use journal_common::aws_sdk_dynamodb::config::{BehaviorVersion, Builder, Credentials, Region};
    use journal_common::aws_sdk_dynamodb::types::{
        AttributeDefinition, BillingMode, GlobalSecondaryIndex, KeySchemaElement, KeyType,
        Projection, ProjectionType, ScalarAttributeType,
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

    fn schema(name: &str, kind: KeyType) -> KeySchemaElement {
        KeySchemaElement::builder()
            .attribute_name(name)
            .key_type(kind)
            .build()
            .unwrap()
    }

    /// Same keys and `UserIndex` as the SAM template.
    async fn create_table(client: &Client, table: &str, store: Store) {
        let [hash, range] = store.key_names();
        let user_index = matches!(store, Store::Entries | Store::Insights | Store::Categories);
        let mut attributes = vec![hash, range];
        if user_index {
            attributes.push("user_id");
        }

        let mut request = client
            .create_table()
            .table_name(table)
            .billing_mode(BillingMode::PayPerRequest)
            .key_schema(schema(hash, KeyType::Hash))
            .key_schema(schema(range, KeyType::Range));
        for name in attributes {
            request = request.attribute_definitions(
                AttributeDefinition::builder()
                    .attribute_name(name)
                    .attribute_type(ScalarAttributeType::S)
                    .build()
                    .unwrap(),
            );
        }
        if user_index {
            request = request.global_secondary_indexes(
                GlobalSecondaryIndex::builder()
                    .index_name("UserIndex")
                    .key_schema(schema("tenant_id", KeyType::Hash))
                    .key_schema(schema("user_id", KeyType::Range))
                    .projection(
                        Projection::builder()
                            .projection_type(ProjectionType::KeysOnly)
                            .build(),
                    )
                    .build()
                    .unwrap(),
            );
        }
        request.send().await.unwrap();
    }

    const STORES: [Store; 5] = [
        Store::Entries,
        Store::Insights,
        Store::Categories,
        Store::Settings,
        Store::Gamification,
    ];

    #[tokio::test]
    #[ignore = "needs DynamoDB Local"]
    async fn erases_only_the_caller_across_real_pages() {
        let client = local_client();
        let run = journal_common::uuid::Uuid::new_v4();
        let tables = Tables {
            entries: format!("entries-{run}"),
            insights: format!("insights-{run}"),
            categories: format!("categories-{run}"),
            settings: format!("settings-{run}"),
            gamification: format!("gamification-{run}"),
        };
        for store in STORES {
            create_table(&client, tables.name(store), store).await;
        }

        let mut rows = fake::rows_for("alice", 7);
        rows.extend(fake::rows_for("bob", 7));
        for row in &rows {
            // `owner` is a test-only marker so leftovers can be attributed.
            let mut put = client
                .put_item()
                .table_name(tables.name(row.store))
                .item("owner", AttributeValue::S(row.user_id.clone()))
                .item("tenant_id", AttributeValue::S(row.tenant_id.clone()))
                .item("user_id", AttributeValue::S(row.user_id.clone()));
            for (name, value) in &row.key {
                put = put.item(*name, AttributeValue::S(value.clone()));
            }
            put.send().await.unwrap();
        }

        let data = DynamoData {
            client: client.clone(),
            tables: tables.clone(),
            page_size: Some(2),
        };
        let owner = Owner {
            tenant_id: "default".into(),
            user_id: "alice".into(),
        };
        let identity = fake::FakeIdentity::default();
        erase_account(&data, &identity, &owner).await.unwrap();
        // A retry after success is harmless.
        erase_account(&data, &identity, &owner).await.unwrap();

        for store in STORES {
            let left = client
                .scan()
                .table_name(tables.name(store))
                .consistent_read(true)
                .send()
                .await
                .unwrap();
            let owners: Vec<_> = left
                .items()
                .iter()
                .map(|item| item["owner"].as_s().unwrap().as_str())
                .collect();
            let expected = rows
                .iter()
                .filter(|r| r.store == store && r.user_id == "bob")
                .count();
            assert_eq!(owners.len(), expected, "{}: {owners:?}", store.name());
            assert!(owners.iter().all(|o| *o == "bob"), "{}", store.name());
            client
                .delete_table()
                .table_name(tables.name(store))
                .send()
                .await
                .unwrap();
        }
    }

    #[tokio::test]
    #[ignore = "needs DynamoDB Local"]
    async fn a_missing_table_is_an_error_not_a_success() {
        let absent = || "absent".to_string();
        let data = DynamoData {
            client: local_client(),
            tables: Tables {
                entries: absent(),
                insights: absent(),
                categories: absent(),
                settings: absent(),
                gamification: absent(),
            },
            page_size: None,
        };
        let owner = Owner {
            tenant_id: "default".into(),
            user_id: "alice".into(),
        };
        let failures = erase_account(&data, &fake::FakeIdentity::default(), &owner)
            .await
            .unwrap_err();
        assert_eq!(failures.len(), STORES.len());
    }
}
