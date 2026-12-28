mod database;
mod file;

use std::fmt;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use super::{database::AppDatabase, redis::RedisService};

#[derive(Debug)]
pub enum CacheError {
    Io(std::io::Error),
    Sql(sea_orm::DbErr),
    Mongo(mongodb::error::Error),
    Redis(redis::RedisError),
    Invalid(&'static str),
    Corrupt(&'static str),
}

impl fmt::Display for CacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "cache I/O: {err}"),
            Self::Sql(err) => write!(f, "SQL cache: {err}"),
            Self::Mongo(err) => write!(f, "MongoDB cache: {err}"),
            Self::Redis(err) => write!(f, "Redis cache: {err}"),
            Self::Invalid(message) | Self::Corrupt(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CacheError {}

impl From<std::io::Error> for CacheError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<sea_orm::DbErr> for CacheError {
    fn from(err: sea_orm::DbErr) -> Self {
        Self::Sql(err)
    }
}

impl From<mongodb::error::Error> for CacheError {
    fn from(err: mongodb::error::Error) -> Self {
        Self::Mongo(err)
    }
}

impl From<redis::RedisError> for CacheError {
    fn from(err: redis::RedisError) -> Self {
        Self::Redis(err)
    }
}

#[derive(Clone)]
enum Backend {
    File(file::FileCache),
    Database(database::DatabaseCache),
    Redis(RedisService),
}

/// One byte-oriented API for the configured cache backend.
#[derive(Clone)]
pub struct Cache {
    backend: Backend,
    prefix: String,
}

impl Cache {
    pub(crate) fn file(root: &Path, prefix: String) -> Result<Self, CacheError> {
        Ok(Self {
            backend: Backend::File(file::FileCache::new(root)?),
            prefix,
        })
    }

    pub(crate) async fn database(db: &AppDatabase, prefix: String) -> Result<Self, CacheError> {
        Ok(Self {
            backend: Backend::Database(database::DatabaseCache::new(db).await?),
            prefix,
        })
    }

    pub(crate) fn redis(redis: RedisService, prefix: String) -> Self {
        Self {
            backend: Backend::Redis(redis),
            prefix,
        }
    }

    pub async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, CacheError> {
        let key = self.key(key)?;
        match &self.backend {
            Backend::File(cache) => cache.get(key).await,
            Backend::Database(cache) => cache.get(&key).await,
            Backend::Redis(redis) => Ok(redis.get(&format!("lds-cache:{key}")).await?),
        }
    }

    /// `None` keeps the value indefinitely; a TTL must be at least one millisecond.
    pub async fn set(
        &self,
        key: &str,
        value: &[u8],
        ttl: Option<Duration>,
    ) -> Result<(), CacheError> {
        let key = self.key(key)?;
        let deadline = deadline(ttl)?;
        match &self.backend {
            Backend::File(cache) => cache.set(key, value.to_vec(), deadline.map(|(_, at)| at)).await,
            Backend::Database(cache) => cache.set(&key, value, deadline.map(|(_, at)| at)).await,
            Backend::Redis(redis) => {
                let mut connection = redis.connection();
                let mut command = redis::cmd("SET");
                command.arg(format!("lds-cache:{key}")).arg(value);
                if let Some((milliseconds, _)) = deadline {
                    command.arg("PX").arg(milliseconds);
                }
                command.query_async::<()>(&mut connection).await?;
                Ok(())
            }
        }
    }

    pub async fn delete(&self, key: &str) -> Result<(), CacheError> {
        let key = self.key(key)?;
        match &self.backend {
            Backend::File(cache) => cache.delete(key).await,
            Backend::Database(cache) => cache.delete(&key).await,
            Backend::Redis(redis) => {
                redis.delete(&format!("lds-cache:{key}")).await?;
                Ok(())
            }
        }
    }

    pub(crate) async fn delete_if_value(&self, key: &str, value: &[u8]) -> Result<bool, CacheError> {
        let key = self.key(key)?;
        match &self.backend {
            Backend::File(cache) => cache.delete_if_value(key, value.to_vec()).await,
            Backend::Database(cache) => cache.delete_if_value(&key, value).await,
            Backend::Redis(redis) => {
                let mut connection = redis.connection();
                let deleted = redis::cmd("EVAL")
                    .arg("if redis.call('GET', KEYS[1]) == ARGV[1] then return redis.call('DEL', KEYS[1]) else return 0 end")
                    .arg(1)
                    .arg(format!("lds-cache:{key}"))
                    .arg(value)
                    .query_async::<u64>(&mut connection)
                    .await?;
                Ok(deleted == 1)
            }
        }
    }

    fn key(&self, key: &str) -> Result<String, CacheError> {
        if key.is_empty() {
            return Err(CacheError::Invalid("cache key must not be empty"));
        }
        let mut digest = Sha256::new();
        digest.update((self.prefix.len() as u64).to_be_bytes());
        digest.update(self.prefix.as_bytes());
        digest.update(key.as_bytes());
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut encoded = String::with_capacity(64);
        for byte in digest.finalize() {
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
        Ok(encoded)
    }
}

fn now_millis() -> Result<i64, CacheError> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| std::io::Error::other(format!("system clock is before the Unix epoch: {err}")))?;
    i64::try_from(elapsed.as_millis())
        .map_err(|_| CacheError::Invalid("system time exceeds the cache timestamp range"))
}

fn deadline(ttl: Option<Duration>) -> Result<Option<(u64, i64)>, CacheError> {
    let Some(ttl) = ttl else {
        return Ok(None);
    };
    let milliseconds = i64::try_from(ttl.as_millis())
        .ok()
        .filter(|value| *value > 0)
        .ok_or(CacheError::Invalid("cache TTL must be at least one millisecond and fit in i64"))?;
    let at = now_millis()?
        .checked_add(milliseconds)
        .ok_or(CacheError::Invalid("cache expiration exceeds the timestamp range"))?;
    Ok(Some((milliseconds as u64, at)))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn namespaces_and_unsafe_keys_are_hashed_without_collisions() {
        let root = tempfile::tempdir().unwrap();
        let first = Cache::file(root.path(), "a".into()).unwrap();
        let second = Cache::file(root.path(), "ab".into()).unwrap();
        assert_ne!(first.key("bc").unwrap(), second.key("c").unwrap());
        assert!(first.key("").is_err());
        assert!(first.key("../outside").unwrap().chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn rejects_zero_submillisecond_and_overflowing_ttls() {
        for duration in [
            Duration::ZERO,
            Duration::from_nanos(1),
            Duration::from_secs(u64::MAX),
        ] {
            assert!(deadline(Some(duration)).is_err());
        }
        assert!(deadline(None).unwrap().is_none());
    }

    #[actix_web::test]
    #[ignore = "requires an isolated Redis-compatible server"]
    async fn redis_cache_contract() {
        let url = std::env::var("LDS_TEST_REDIS_URL").expect("set LDS_TEST_REDIS_URL");
        let redis = RedisService::connect(&url).await.unwrap();
        let cache = Cache::redis(redis.clone(), format!("lds-test-{}", std::process::id()));
        let other = Cache::redis(redis, format!("lds-other-{}", std::process::id()));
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
}
