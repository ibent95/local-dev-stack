use std::time::Duration;

use mongodb::bson::{doc, spec::BinarySubtype, Binary, Bson, DateTime, Document};
use mongodb::options::IndexOptions;
use mongodb::{Collection, IndexModel};
use sea_orm::sea_query::{Alias, Expr, ExprTrait, OnConflict, Query};
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection};

use super::{now_millis, CacheError};
use crate::shared::database::AppDatabase;

const TABLE: &str = "lds_cache_entries";

#[derive(Clone)]
pub(super) enum DatabaseCache {
    Sql(DatabaseConnection),
    Mongo(Collection<Document>),
}

impl DatabaseCache {
    pub(super) async fn new(db: &AppDatabase) -> Result<Self, CacheError> {
        match db {
            AppDatabase::Sql(db) => {
                let value_type = match db.get_database_backend() {
                    DatabaseBackend::MySql => "LONGBLOB",
                    DatabaseBackend::Postgres => "BYTEA",
                    DatabaseBackend::Sqlite => "BLOB",
                    _ => return Err(CacheError::Invalid("unsupported SQL cache backend")),
                };
                db.execute_unprepared(&format!(
                    "CREATE TABLE IF NOT EXISTS {TABLE} \
                     (cache_key VARCHAR(64) PRIMARY KEY, cache_value {value_type} NOT NULL, expires_at BIGINT)"
                ))
                .await?;
                Ok(Self::Sql(db.clone()))
            }
            AppDatabase::Mongo(db) => {
                let collection = db.collection::<Document>(TABLE);
                let options = IndexOptions::builder()
                    .name("lds_cache_expiration".to_owned())
                    .expire_after(Duration::ZERO)
                    .build();
                let index = IndexModel::builder()
                    .keys(doc! { "expires_at": 1 })
                    .options(options)
                    .build();
                collection.create_index(index).await?;
                Ok(Self::Mongo(collection))
            }
        }
    }

    pub(super) async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, CacheError> {
        match self {
            Self::Sql(db) => {
                let query = Query::select()
                    .columns([Alias::new("cache_value"), Alias::new("expires_at")])
                    .from(Alias::new(TABLE))
                    .and_where(Expr::col(Alias::new("cache_key")).eq(key))
                    .to_owned();
                let Some(row) = db.query_one(&query).await? else {
                    return Ok(None);
                };
                let expires_at: Option<i64> = row.try_get("", "expires_at")?;
                if let Some(expires_at) = expires_at {
                    let now = now_millis()?;
                    if expires_at <= now {
                        let query = Query::delete()
                            .from_table(Alias::new(TABLE))
                            .and_where(Expr::col(Alias::new("cache_key")).eq(key))
                            .and_where(Expr::col(Alias::new("expires_at")).lte(now))
                            .to_owned();
                        db.execute(&query).await?;
                        return Ok(None);
                    }
                }
                Ok(Some(row.try_get("", "cache_value")?))
            }
            Self::Mongo(collection) => {
                let Some(entry) = collection.find_one(doc! { "_id": key }).await? else {
                    return Ok(None);
                };
                mongo_value(entry)
            }
        }
    }

    pub(super) async fn set(
        &self,
        key: &str,
        value: &[u8],
        expires_at: Option<i64>,
    ) -> Result<(), CacheError> {
        match self {
            Self::Sql(db) => {
                let query = Query::insert()
                    .into_table(Alias::new(TABLE))
                    .columns([
                        Alias::new("cache_key"),
                        Alias::new("cache_value"),
                        Alias::new("expires_at"),
                    ])
                    .values_panic([key.into(), value.to_vec().into(), expires_at.into()])
                    .on_conflict(
                        OnConflict::column(Alias::new("cache_key"))
                            .update_columns([Alias::new("cache_value"), Alias::new("expires_at")])
                            .to_owned(),
                    )
                    .to_owned();
                db.execute(&query).await?;
            }
            Self::Mongo(collection) => {
                let mut entry = doc! {
                    "_id": key,
                    "value": Bson::Binary(Binary {
                        subtype: BinarySubtype::Generic,
                        bytes: value.to_vec(),
                    }),
                };
                if let Some(expires_at) = expires_at {
                    entry.insert("expires_at", DateTime::from_millis(expires_at));
                }
                collection
                    .replace_one(doc! { "_id": key }, entry)
                    .upsert(true)
                    .await?;
            }
        }
        Ok(())
    }

    pub(super) async fn delete(&self, key: &str) -> Result<(), CacheError> {
        match self {
            Self::Sql(db) => {
                let query = Query::delete()
                    .from_table(Alias::new(TABLE))
                    .and_where(Expr::col(Alias::new("cache_key")).eq(key))
                    .to_owned();
                db.execute(&query).await?;
            }
            Self::Mongo(collection) => {
                collection.delete_one(doc! { "_id": key }).await?;
            }
        }
        Ok(())
    }

    pub(super) async fn delete_if_value(&self, key: &str, value: &[u8]) -> Result<bool, CacheError> {
        let now = now_millis()?;
        match self {
            Self::Sql(db) => {
                let query = Query::delete()
                    .from_table(Alias::new(TABLE))
                    .and_where(Expr::col(Alias::new("cache_key")).eq(key))
                    .and_where(Expr::col(Alias::new("cache_value")).eq(value.to_vec()))
                    .and_where(
                        Expr::col(Alias::new("expires_at")).is_null()
                            .or(Expr::col(Alias::new("expires_at")).gt(now)),
                    )
                    .to_owned();
                Ok(db.execute(&query).await?.rows_affected() == 1)
            }
            Self::Mongo(collection) => {
                let result = collection.delete_one(doc! {
                    "_id": key,
                    "value": Bson::Binary(Binary {
                        subtype: BinarySubtype::Generic,
                        bytes: value.to_vec(),
                    }),
                    "$or": [
                        { "expires_at": { "$exists": false } },
                        { "expires_at": { "$gt": DateTime::from_millis(now) } },
                    ],
                }).await?;
                Ok(result.deleted_count == 1)
            }
        }
    }
}

fn mongo_value(entry: Document) -> Result<Option<Vec<u8>>, CacheError> {
    match entry.get("expires_at") {
        Some(Bson::DateTime(at)) if at.timestamp_millis() <= now_millis()? => return Ok(None),
        Some(Bson::DateTime(_)) | None => {}
        Some(_) => return Err(CacheError::Corrupt("MongoDB cache entry has an invalid expiration")),
    }
    match entry.get("value") {
        Some(Bson::Binary(value)) if value.subtype == BinarySubtype::Generic => {
            Ok(Some(value.bytes.clone()))
        }
        _ => Err(CacheError::Corrupt("MongoDB cache entry has an invalid value")),
    }
}

#[cfg(test)]
mod tests {
    use sea_orm::Database;

    use super::*;
    use crate::shared::cache::Cache;

    #[actix_web::test]
    async fn sql_cache_handles_expiration_overwrites_and_binary_values() {
        let db = AppDatabase::Sql(Database::connect("sqlite::memory:").await.unwrap());
        let cache = Cache::database(&db, "first".into()).await.unwrap();
        let other = Cache::database(&db, "second".into()).await.unwrap();
        cache.set("key", b"\0value", Some(Duration::from_millis(500))).await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), Some(b"\0value".to_vec()));
        assert_eq!(other.get("key").await.unwrap(), None);
        tokio::time::sleep(Duration::from_millis(700)).await;
        assert!(!cache.delete_if_value("key", b"\0value").await.unwrap());
        assert_eq!(cache.get("key").await.unwrap(), None);
        cache.set("key", b"new", Some(Duration::from_secs(30))).await.unwrap();
        cache.set("key", b"permanent", None).await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), Some(b"permanent".to_vec()));
        cache.delete("key").await.unwrap();
        cache.delete("key").await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), None);
    }

    #[actix_web::test]
    async fn sql_conditional_deletes_consume_an_entry_once() {
        let db = AppDatabase::Sql(Database::connect("sqlite::memory:").await.unwrap());
        let cache = Cache::database(&db, "test".into()).await.unwrap();
        cache.set("key", b"\0value", None).await.unwrap();
        assert!(!cache.delete_if_value("key", b"wrong").await.unwrap());
        let mut tasks = Vec::new();
        for _ in 0..12 {
            let cache = cache.clone();
            tasks.push(tokio::spawn(async move {
                cache.delete_if_value("key", b"\0value").await.unwrap()
            }));
        }
        let mut deleted = 0;
        for task in tasks {
            deleted += usize::from(task.await.unwrap());
        }
        assert_eq!(deleted, 1);
        assert_eq!(cache.get("key").await.unwrap(), None);
    }

    #[test]
    fn mongo_expiration_is_enforced_before_ttl_cleanup() {
        let value = Bson::Binary(Binary {
            subtype: BinarySubtype::Generic,
            bytes: b"value".to_vec(),
        });
        let expired = doc! {
            "value": value.clone(),
            "expires_at": DateTime::from_millis(now_millis().unwrap() - 1),
        };
        assert_eq!(mongo_value(expired).unwrap(), None);
        assert_eq!(mongo_value(doc! { "value": value }).unwrap(), Some(b"value".to_vec()));
        assert!(matches!(
            mongo_value(doc! { "value": "not binary" }),
            Err(CacheError::Corrupt(_))
        ));
    }

    #[actix_web::test]
    #[ignore = "requires an isolated PostgreSQL database"]
    async fn postgres_cache_contract() {
        let url = std::env::var("LDS_TEST_POSTGRES_URL").expect("set LDS_TEST_POSTGRES_URL");
        let db = AppDatabase::Sql(Database::connect(&url).await.unwrap());
        let cache = Cache::database(&db, format!("lds-test-{}", std::process::id()))
            .await
            .unwrap();
        let other = Cache::database(&db, format!("lds-other-{}", std::process::id()))
            .await
            .unwrap();
        cache.set("key", b"\0value", Some(Duration::from_millis(500))).await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), Some(b"\0value".to_vec()));
        assert_eq!(other.get("key").await.unwrap(), None);
        tokio::time::sleep(Duration::from_millis(700)).await;
        assert!(!cache.delete_if_value("key", b"\0value").await.unwrap());
        assert_eq!(cache.get("key").await.unwrap(), None);
        cache.set("key", b"temporary", Some(Duration::from_secs(30))).await.unwrap();
        cache.set("key", b"permanent", None).await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), Some(b"permanent".to_vec()));
        assert!(!cache.delete_if_value("key", b"wrong").await.unwrap());
        assert!(cache.delete_if_value("key", b"permanent").await.unwrap());
        assert!(!cache.delete_if_value("key", b"permanent").await.unwrap());
        cache.set("race", b"value", None).await.unwrap();
        let (first, second) = tokio::join!(
            cache.delete_if_value("race", b"value"),
            cache.delete_if_value("race", b"value"),
        );
        assert_ne!(first.unwrap(), second.unwrap());
        cache.delete("key").await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), None);
    }

    #[actix_web::test]
    #[ignore = "requires an isolated MongoDB server or protocol mock"]
    async fn mongo_cache_and_repository_contract() {
        use actix_web::{http::StatusCode, test, web, App};
        use crate::models::example_model::Model;
        use crate::services::example_service;
        use crate::state::AppState;

        let db = crate::bootstrap::database::establish_connection().await.unwrap();
        let AppDatabase::Mongo(mongo) = &db else {
            panic!("set DB_DRIVER=mongodb and DB_* to an isolated MongoDB server");
        };
        db.ping().await.unwrap();
        let model = Model {
            id: 42,
            name: "Example".into(),
            internal_code: Some("private".into()),
        };
        mongo
            .collection::<Model>("examples")
            .replace_one(doc! { "_id": 42_i64 }, model.clone())
            .upsert(true)
            .await
            .unwrap();
        assert_eq!(example_service::find_by_id(&db, 42).await.unwrap(), model);
        let cache = Cache::database(&db, format!("lds-test-{}", std::process::id()))
            .await
            .unwrap();
        let storage_dir = tempfile::tempdir().unwrap();
        let storage = crate::bootstrap::storage::local(storage_dir.path()).unwrap();
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(AppState {
                    db: db.clone(),
                    cache: cache.clone(),
                    redis: None,
                    storage,
                    auth: None,
                    keycloak: None,
                    ldap: None,
                    search: None,
                    hostname: "test".into(),
                    environment: crate::config::app::Environment::Production,
                    debug: false,
                }))
                .service(crate::controllers::health_controller::health),
        )
        .await;
        let response = test::call_service(
            &app,
            test::TestRequest::get().uri("/health").to_request(),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        cache.set("key", b"\0value", Some(Duration::from_millis(500))).await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), Some(b"\0value".to_vec()));
        tokio::time::sleep(Duration::from_millis(700)).await;
        assert!(!cache.delete_if_value("key", b"\0value").await.unwrap());
        assert_eq!(cache.get("key").await.unwrap(), None);
        cache.set("key", b"temporary", Some(Duration::from_secs(30))).await.unwrap();
        cache.set("key", b"permanent", None).await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), Some(b"permanent".to_vec()));
        assert!(!cache.delete_if_value("key", b"wrong").await.unwrap());
        assert!(cache.delete_if_value("key", b"permanent").await.unwrap());
        assert!(!cache.delete_if_value("key", b"permanent").await.unwrap());
        cache.set("race", b"value", None).await.unwrap();
        let (first, second) = tokio::join!(
            cache.delete_if_value("race", b"value"),
            cache.delete_if_value("race", b"value"),
        );
        assert_ne!(first.unwrap(), second.unwrap());
        cache.delete("key").await.unwrap();
        assert_eq!(cache.get("key").await.unwrap(), None);
    }
}
