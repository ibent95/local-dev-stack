//! `CACHE_*` settings: select the cache driver.

use std::io;

use super::{invalid, setting};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheDriver {
    File,
    Database,
    Redis,
}

impl CacheDriver {
    fn parse(value: &str) -> io::Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "file" => Ok(Self::File),
            "database" => Ok(Self::Database),
            "redis" => Ok(Self::Redis),
            _ => Err(invalid("CACHE_DRIVER must be file, database, or redis")),
        }
    }
}

pub(crate) fn driver() -> io::Result<CacheDriver> {
    CacheDriver::parse(setting("CACHE_DRIVER")?.as_deref().unwrap_or("file"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_driver_validation_is_explicit() {
        assert_eq!(CacheDriver::parse("FILE").unwrap(), CacheDriver::File);
        assert_eq!(CacheDriver::parse("database").unwrap(), CacheDriver::Database);
        assert_eq!(CacheDriver::parse("redis").unwrap(), CacheDriver::Redis);
        assert!(CacheDriver::parse("unknown").unwrap_err().to_string().contains("CACHE_DRIVER"));
    }
}
