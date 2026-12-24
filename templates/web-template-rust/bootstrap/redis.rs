use crate::config::redis::RedisSettings;
use crate::config::connection_error;
use crate::shared::redis::RedisService;

/// Connect for direct use or when the cache requires Redis.
pub async fn connect(required_for_cache: bool) -> Result<Option<RedisService>, Box<dyn std::error::Error>> {
    let Some(url) = RedisSettings::from_env()?.url(required_for_cache)? else {
        return Ok(None);
    };
    let service = RedisService::connect(&url)
        .await
        .map_err(|err| connection_error("Redis", &url, err))?;
    Ok(Some(service))
}
