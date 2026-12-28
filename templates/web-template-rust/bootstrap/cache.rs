use std::path::Path;

use crate::config::cache::CacheDriver;
use crate::config::{invalid, setting};
use crate::shared::{cache::Cache, database::AppDatabase, redis::RedisService};

pub async fn configure(
    driver: CacheDriver,
    db: &AppDatabase,
    redis: Option<&RedisService>,
) -> Result<Cache, Box<dyn std::error::Error>> {
    let prefix = setting("CACHE_PREFIX")?.unwrap_or_else(|| env!("CARGO_PKG_NAME").to_owned());
    match driver {
        CacheDriver::File => {
            let root = setting("CACHE_ROOT")?.unwrap_or_else(|| "data/cache".into());
            Ok(Cache::file(Path::new(&root), prefix)?)
        }
        CacheDriver::Database => Ok(Cache::database(db, prefix).await?),
        CacheDriver::Redis => {
            let redis = redis.ok_or_else(|| invalid("CACHE_DRIVER=redis requires Redis"))?;
            Ok(Cache::redis(redis.clone(), prefix))
        }
    }
}
