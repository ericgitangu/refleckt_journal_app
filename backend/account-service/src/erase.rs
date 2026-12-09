//! Account erasure, independent of the AWS SDK so it can be tested directly.

use std::collections::BTreeMap;
use std::future::Future;

/// Every table that holds per-user data. The prompts table is shared content
/// with no owner attribute, so it is deliberately absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Store {
    Entries,
    Insights,
    Categories,
    Settings,
    Gamification,
}

impl Store {
    pub fn name(self) -> &'static str {
        match self {
            Store::Entries => "entries",
            Store::Insights => "insights",
            Store::Categories => "categories",
            Store::Settings => "settings",
            Store::Gamification => "rewards",
        }
    }

    /// Primary key attributes, as declared in the SAM template.
    pub fn key_names(self) -> [&'static str; 2] {
        match self {
            Store::Entries | Store::Categories => ["id", "tenant_id"],
            Store::Insights => ["entry_id", "tenant_id"],
            Store::Settings => ["tenant_id", "user_id"],
            Store::Gamification => ["pk", "sk"],
        }
    }
}

/// The account being erased. Only ever built from verified token claims.
#[derive(Debug, Clone)]
pub struct Owner {
    pub tenant_id: String,
    pub user_id: String,
}

/// A primary key: attribute name to string value.
pub type Key = BTreeMap<&'static str, String>;

pub struct Page<C> {
    pub keys: Vec<Key>,
    pub next: Option<C>,
}

pub type StoreResult<T> = Result<T, String>;

pub trait UserData: Sync {
    type Cursor: Send;

    /// One page of the primary keys that `owner` has in `store`.
    fn list(
        &self,
        store: Store,
        owner: &Owner,
        cursor: Option<Self::Cursor>,
    ) -> impl Future<Output = StoreResult<Page<Self::Cursor>>> + Send;

    /// Delete one item. Deleting a missing item must succeed.
    fn delete(&self, store: Store, key: &Key) -> impl Future<Output = StoreResult<()>> + Send;
}

pub trait IdentityProvider: Sync {
    /// Remove the sign-in record, if there is one. Missing users are success.
    fn delete_user(&self, user_id: &str) -> impl Future<Output = StoreResult<()>> + Send;
}

#[derive(Debug, PartialEq, Eq)]
pub struct Failure {
    pub area: &'static str,
    pub reason: String,
}

/// Erase everything `owner` has. Every area is attempted even if an earlier one
/// fails, so a retry has as little left to do as possible. The sign-in record is
/// only removed once all data is gone, so the person can still sign in to retry.
pub async fn erase_account<D: UserData, I: IdentityProvider>(
    data: &D,
    identity: &I,
    owner: &Owner,
) -> Result<(), Vec<Failure>> {
    let mut failures = Vec::new();

    // Entries go first: once an entry is gone, the AI service's conditional
    // write can no longer attach new insights to it.
    for store in [
        Store::Entries,
        Store::Insights,
        Store::Categories,
        Store::Settings,
        Store::Gamification,
    ] {
        if let Err(reason) = erase_store(data, store, owner).await {
            failures.push(Failure {
                area: store.name(),
                reason,
            });
        }
    }

    if failures.is_empty() {
        if let Err(reason) = identity.delete_user(&owner.user_id).await {
            failures.push(Failure {
                area: "sign-in",
                reason,
            });
        }
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}

async fn erase_store<D: UserData>(data: &D, store: Store, owner: &Owner) -> StoreResult<()> {
    let mut cursor = None;
    loop {
        let page = data.list(store, owner, cursor).await?;
        for key in &page.keys {
            data.delete(store, key).await?;

            // An insight shares its entry's id. Deleting it by key here does
            // not depend on the insights index having caught up.
            if store == Store::Entries {
                data.delete(Store::Insights, &insight_key(key)?).await?;
            }
        }
        match page.next {
            Some(next) => cursor = Some(next),
            None => return Ok(()),
        }
    }
}

fn insight_key(entry_key: &Key) -> StoreResult<Key> {
    let id = entry_key.get("id").ok_or("entry key has no id")?;
    let tenant = entry_key
        .get("tenant_id")
        .ok_or("entry key has no tenant_id")?;
    Ok(Key::from([
        ("entry_id", id.clone()),
        ("tenant_id", tenant.clone()),
    ]))
}

#[cfg(test)]
pub mod fake {
    use super::*;
    use std::sync::Mutex;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Row {
        pub store: Store,
        pub tenant_id: String,
        pub user_id: String,
        pub key: Key,
    }

    /// In-memory tables that page like DynamoDB does.
    pub struct FakeData {
        pub rows: Mutex<Vec<Row>>,
        pub page_size: usize,
        pub fail_list: Mutex<Option<Store>>,
        pub fail_delete: Mutex<Option<Store>>,
        pub pages_served: Mutex<usize>,
    }

    impl FakeData {
        pub fn new(rows: Vec<Row>, page_size: usize) -> Self {
            Self {
                rows: Mutex::new(rows),
                page_size,
                fail_list: Mutex::new(None),
                fail_delete: Mutex::new(None),
                pages_served: Mutex::new(0),
            }
        }

        pub fn owners_left(&self) -> Vec<(Store, String)> {
            let mut left: Vec<_> = self
                .rows
                .lock()
                .unwrap()
                .iter()
                .map(|r| (r.store, r.user_id.clone()))
                .collect();
            left.sort();
            left
        }
    }

    impl UserData for FakeData {
        /// The last key returned, rendered as text.
        type Cursor = String;

        async fn list(
            &self,
            store: Store,
            owner: &Owner,
            cursor: Option<String>,
        ) -> StoreResult<Page<String>> {
            if *self.fail_list.lock().unwrap() == Some(store) {
                return Err("query throttled".into());
            }
            *self.pages_served.lock().unwrap() += 1;
            let rows = self.rows.lock().unwrap();
            let mut matching: Vec<Key> = rows
                .iter()
                .filter(|r| {
                    r.store == store
                        && r.user_id == owner.user_id
                        && (store == Store::Gamification || r.tenant_id == owner.tenant_id)
                })
                .map(|r| r.key.clone())
                .collect();
            matching.sort_by_key(|k| format!("{k:?}"));
            // Resume after the cursor, so deleting during paging skips nothing.
            if let Some(after) = cursor {
                matching.retain(|k| format!("{k:?}") > after);
            }
            let more = matching.len() > self.page_size;
            matching.truncate(self.page_size);
            let next = if more {
                matching.last().map(|k| format!("{k:?}"))
            } else {
                None
            };
            Ok(Page {
                keys: matching,
                next,
            })
        }

        async fn delete(&self, store: Store, key: &Key) -> StoreResult<()> {
            if *self.fail_delete.lock().unwrap() == Some(store) {
                return Err("delete denied".into());
            }
            self.rows
                .lock()
                .unwrap()
                .retain(|r| !(r.store == store && &r.key == key));
            Ok(())
        }
    }

    #[derive(Default)]
    pub struct FakeIdentity {
        pub deleted: Mutex<Vec<String>>,
        pub fail: bool,
    }

    impl IdentityProvider for FakeIdentity {
        async fn delete_user(&self, user_id: &str) -> StoreResult<()> {
            if self.fail {
                return Err("identity provider unavailable".into());
            }
            self.deleted.lock().unwrap().push(user_id.to_string());
            Ok(())
        }
    }

    pub fn rows_for(user: &str, entries: usize) -> Vec<Row> {
        let row = |store: Store, a: String, b: String| {
            let [first, second] = store.key_names();
            Row {
                store,
                tenant_id: "default".into(),
                user_id: user.into(),
                key: Key::from([(first, a), (second, b)]),
            }
        };
        let mut rows = Vec::new();
        for n in 0..entries {
            let id = format!("{user}-entry-{n}");
            rows.push(row(Store::Entries, id.clone(), "default".into()));
            rows.push(row(Store::Insights, id, "default".into()));
        }
        // An insight whose entry was deleted before this feature existed.
        rows.push(row(
            Store::Insights,
            format!("{user}-orphan"),
            "default".into(),
        ));
        for n in 0..3 {
            rows.push(row(
                Store::Categories,
                format!("{user}-cat-{n}"),
                "default".into(),
            ));
        }
        rows.push(row(Store::Settings, "default".into(), user.into()));
        rows.push(row(
            Store::Gamification,
            format!("USER#{user}"),
            "STATS".into(),
        ));
        for n in 0..4 {
            rows.push(row(
                Store::Gamification,
                format!("USER#{user}"),
                format!("TXN#{n}"),
            ));
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::fake::*;
    use super::*;

    fn alice() -> Owner {
        Owner {
            tenant_id: "default".into(),
            user_id: "alice".into(),
        }
    }

    fn two_users() -> FakeData {
        let mut rows = rows_for("alice", 7);
        rows.extend(rows_for("bob", 7));
        FakeData::new(rows, 2)
    }

    #[tokio::test]
    async fn erases_every_page_of_the_caller_and_nothing_else() {
        let data = two_users();
        let identity = FakeIdentity::default();
        let mut bob_before: Vec<_> = rows_for("bob", 7)
            .into_iter()
            .map(|r| (r.store, r.user_id))
            .collect();
        bob_before.sort();

        erase_account(&data, &identity, &alice()).await.unwrap();

        assert_eq!(data.owners_left(), bob_before);
        // Seven entries at two per page cannot be done in one query per table.
        assert!(*data.pages_served.lock().unwrap() > 5);
        assert_eq!(*identity.deleted.lock().unwrap(), vec!["alice".to_string()]);
    }

    #[tokio::test]
    async fn running_twice_succeeds() {
        let data = two_users();
        let identity = FakeIdentity::default();
        erase_account(&data, &identity, &alice()).await.unwrap();
        erase_account(&data, &identity, &alice()).await.unwrap();
        assert!(data.owners_left().iter().all(|(_, user)| user == "bob"));
    }

    #[tokio::test]
    async fn a_failed_delete_is_reported_and_keeps_the_sign_in() {
        let data = two_users();
        *data.fail_delete.lock().unwrap() = Some(Store::Categories);
        let identity = FakeIdentity::default();

        let failures = erase_account(&data, &identity, &alice()).await.unwrap_err();

        assert_eq!(
            failures,
            vec![Failure {
                area: "categories",
                reason: "delete denied".into()
            }]
        );
        assert!(identity.deleted.lock().unwrap().is_empty());
        // Other areas were still erased.
        assert!(!data
            .owners_left()
            .contains(&(Store::Gamification, "alice".to_string())));

        // Retry once the fault clears.
        *data.fail_delete.lock().unwrap() = None;
        erase_account(&data, &identity, &alice()).await.unwrap();
        assert!(data.owners_left().iter().all(|(_, user)| user == "bob"));
    }

    #[tokio::test]
    async fn a_failed_query_is_reported() {
        let data = two_users();
        *data.fail_list.lock().unwrap() = Some(Store::Gamification);
        let failures = erase_account(&data, &FakeIdentity::default(), &alice())
            .await
            .unwrap_err();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].area, "rewards");
    }

    #[tokio::test]
    async fn a_failed_sign_in_removal_is_reported() {
        let data = two_users();
        let identity = FakeIdentity {
            fail: true,
            ..Default::default()
        };
        let failures = erase_account(&data, &identity, &alice()).await.unwrap_err();
        assert_eq!(failures[0].area, "sign-in");
    }
}
