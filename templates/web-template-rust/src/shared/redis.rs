use redis::{aio::ConnectionManager, AsyncCommands, RedisResult};

/// A cloneable connection manager for direct Redis operations.
#[derive(Clone)]
pub struct RedisService {
    connection: ConnectionManager,
}

impl RedisService {
    pub async fn connect(url: &str) -> RedisResult<Self> {
        super::tls::init()?;
        let client = redis::Client::open(url)?;
        let connection = ConnectionManager::new(client).await?;
        Ok(Self { connection })
    }

    pub async fn get(&self, key: &str) -> RedisResult<Option<Vec<u8>>> {
        self.connection.clone().get(key).await
    }

    pub async fn set(&self, key: &str, value: &[u8]) -> RedisResult<()> {
        self.connection.clone().set(key, value).await
    }

    pub async fn delete(&self, key: &str) -> RedisResult<usize> {
        self.connection.clone().del(key).await
    }

    /// Access Redis commands beyond the convenience methods above.
    pub fn connection(&self) -> ConnectionManager {
        self.connection.clone()
    }
}
