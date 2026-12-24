//! `REDIS_*` settings: resolve an optional Redis URL.

use std::io;

use super::{invalid, network_url, port, setting, validate_url};

#[derive(Default)]
pub(crate) struct RedisSettings {
    enabled: Option<String>,
    url: Option<String>,
    host: Option<String>,
    port: Option<String>,
    database: Option<String>,
    username: Option<String>,
    password: Option<String>,
}

impl RedisSettings {
    pub(crate) fn from_env() -> io::Result<Self> {
        Ok(Self {
            enabled: setting("REDIS_ENABLED")?,
            url: setting("REDIS_URL")?,
            host: setting("REDIS_HOST")?,
            port: setting("REDIS_PORT")?,
            database: setting("REDIS_DATABASE")?,
            username: setting("REDIS_USERNAME")?,
            password: setting("REDIS_PASSWORD")?,
        })
    }

    pub(crate) fn url(&self, required_for_cache: bool) -> io::Result<Option<String>> {
        let enabled = match self
            .enabled
            .as_deref()
            .unwrap_or("false")
            .to_ascii_lowercase()
            .as_str()
        {
            "false" | "0" => false,
            "true" | "1" => true,
            _ => return Err(invalid("REDIS_ENABLED must be true or false")),
        };
        if !enabled && !required_for_cache {
            return Ok(None);
        }

        if let Some(url) = &self.url {
            let parsed = validate_url(url, &["redis", "rediss"], "REDIS_URL")?;
            if !parsed.username().is_empty() && parsed.password().is_none() {
                return Err(invalid("REDIS_URL requires a password with its username"));
            }
            return Ok(Some(url.clone()));
        }
        if self.username.is_some() && self.password.is_none() {
            return Err(invalid(
                "REDIS_PASSWORD is required when REDIS_USERNAME is set",
            ));
        }
        let database = self.database.as_deref().unwrap_or("0");
        database
            .parse::<u32>()
            .map_err(|_| invalid("REDIS_DATABASE must be a non-negative integer"))?;
        network_url(
            "redis",
            self.host.as_deref().unwrap_or("redis"),
            port(self.port.as_deref(), 6379, "REDIS_PORT")?,
            database,
            self.username.as_deref(),
            self.password.as_deref(),
            "REDIS_HOST",
        )
        .map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redis_is_opt_in_and_url_takes_precedence() {
        assert!(RedisSettings::default().url(false).unwrap().is_none());
        assert!(RedisSettings::default().url(true).unwrap().is_some());
        let settings = RedisSettings {
            enabled: Some("true".into()),
            url: Some("rediss://cache:6380/2".into()),
            host: Some("ignored".into()),
            ..Default::default()
        };
        assert_eq!(settings.url(false).unwrap().unwrap(), "rediss://cache:6380/2");
    }

    #[test]
    fn redis_components_escape_password_and_validate_settings() {
        let settings = RedisSettings {
            enabled: Some("1".into()),
            password: Some("p@ss:/?#%2F".into()),
            database: Some("2".into()),
            ..Default::default()
        };
        let url = url::Url::parse(&settings.url(false).unwrap().unwrap()).unwrap();
        assert_eq!(url.host_str(), Some("redis"));
        assert_eq!(url.password(), Some("p%40ss%3A%2F%3F%23%252F"));
        assert_eq!(url.path(), "/2");
        let invalid = RedisSettings {
            enabled: Some("perhaps".into()),
            ..Default::default()
        };
        assert!(invalid.url(false).is_err());
        let invalid = RedisSettings {
            enabled: Some("true".into()),
            database: Some("-1".into()),
            ..Default::default()
        };
        assert!(invalid.url(false).is_err());
        let invalid = RedisSettings {
            enabled: Some("true".into()),
            username: Some("acl-user".into()),
            ..Default::default()
        };
        assert!(
            invalid
                .url(false)
                .unwrap_err()
                .to_string()
                .contains("REDIS_PASSWORD")
        );
        let invalid = RedisSettings {
            enabled: Some("true".into()),
            url: Some("redis://acl-user@redis:6379/0".into()),
            ..Default::default()
        };
        assert!(invalid.url(false).unwrap_err().to_string().contains("REDIS_URL"));
    }
}
