//! `DB_*` settings: pick the driver and build a validated connection URL.

use std::io;
use std::path::Path;

use percent_encoding::{percent_decode_str, percent_encode, AsciiSet, CONTROLS};

use super::{invalid, network_url, port, setting, validate_url};

const SQLITE_PATH_ENCODE: &AsciiSet = &CONTROLS.add(b' ').add(b'%').add(b'#').add(b'?');

#[derive(Default)]
pub(crate) struct DatabaseSettings {
    driver: Option<String>,
    legacy_driver: Option<String>,
    legacy_url_configured: bool,
    host: Option<String>,
    port: Option<String>,
    database: Option<String>,
    username: Option<String>,
    password: Option<String>,
    auth_database: Option<String>,
    replica_set: Option<String>,
    direct_connection: Option<String>,
    tls: Option<String>,
}

impl DatabaseSettings {
    pub(crate) fn from_env() -> io::Result<Self> {
        let driver = setting("DB_DRIVER")?;
        let legacy_driver = setting("DB_CONNECTION")?;
        let legacy_url_configured = driver.is_none()
            && legacy_driver.is_none()
            && setting("DATABASE_URL")?.is_some();
        Ok(Self {
            driver,
            legacy_driver,
            legacy_url_configured,
            host: setting("DB_HOST")?,
            port: setting("DB_PORT")?,
            database: setting("DB_DATABASE")?,
            username: setting("DB_USERNAME")?,
            password: setting("DB_PASSWORD")?,
            auth_database: setting("DB_AUTH_DATABASE")?,
            replica_set: setting("DB_REPLICA_SET")?,
            direct_connection: setting("DB_DIRECT_CONNECTION")?,
            tls: setting("DB_TLS")?,
        })
    }

    pub(crate) fn driver(&self) -> io::Result<&str> {
        let Some(driver) = self.driver.as_deref() else {
            if self.legacy_driver.is_some() {
                return Err(invalid(
                    "DB_CONNECTION was renamed; set DB_DRIVER to its previous value",
                ));
            }
            if self.legacy_url_configured {
                return Err(invalid(
                    "DATABASE_URL is no longer supported; configure DB_DRIVER and DB_* instead",
                ));
            }
            return Ok("sqlite");
        };
        if let Some(old) = &self.legacy_driver {
            let normalize = |value: &str| match value.to_ascii_lowercase().as_str() {
                "postgresql" => "postgres".to_owned(),
                "mongo" => "mongodb".to_owned(),
                other => other.to_owned(),
            };
            if normalize(driver) != normalize(old) {
                return Err(invalid(
                    "DB_DRIVER and legacy DB_CONNECTION disagree; remove DB_CONNECTION",
                ));
            }
        }
        Ok(driver)
    }

    /// Selected database name, or the `app` default.
    pub(crate) fn name(&self) -> &str {
        self.database.as_deref().unwrap_or("app")
    }

    pub(crate) fn url(&self) -> io::Result<String> {
        let driver = self.driver()?.to_ascii_lowercase();

        match driver.as_str() {
            "sqlite" => {
                let path = self.database.as_deref().unwrap_or("data/app.db");
                if path == ":memory:" {
                    return Ok("sqlite::memory:".to_owned());
                }
                let encoded = percent_encode(path.as_bytes(), SQLITE_PATH_ENCODE);
                let url = format!("sqlite:{encoded}?mode=rwc");
                validate_url(&url, &["sqlite"], "DB_DATABASE")?;
                Ok(url)
            }
            "postgres" | "postgresql" | "mysql" | "mariadb" => {
                let (scheme, default_host, default_port) = match driver.as_str() {
                    "postgres" | "postgresql" => ("postgres", "postgres", 5432),
                    "mariadb" => ("mysql", "mariadb", 3306),
                    _ => ("mysql", "mysql", 3306),
                };
                network_url(
                    scheme,
                    self.host.as_deref().unwrap_or(default_host),
                    port(self.port.as_deref(), default_port, "DB_PORT")?,
                    self.database.as_deref().unwrap_or("app"),
                    Some(self.username.as_deref().unwrap_or("app")),
                    self.password.as_deref(),
                    "DB_HOST",
                )
            }
            "mongo" | "mongodb" => self.mongo_url(),
            _ => Err(invalid(
                "DB_DRIVER must be sqlite, postgres, postgresql, mysql, mariadb, or mongodb",
            )),
        }
    }

    fn mongo_url(&self) -> io::Result<String> {
        let database = self.database.as_deref().unwrap_or("app");
        validate_mongo_database(database, "DB_DATABASE")?;
        if self.username.is_some() != self.password.is_some() {
            return Err(invalid(
                "MongoDB requires both DB_USERNAME and DB_PASSWORD, or neither",
            ));
        }
        if self.auth_database.is_some() && self.username.is_none() {
            return Err(invalid("DB_AUTH_DATABASE requires MongoDB credentials"));
        }
        let auth_database = self.auth_database.as_deref().unwrap_or(database);
        validate_mongo_database(auth_database, "DB_AUTH_DATABASE")?;
        let url = network_url(
            "mongodb",
            self.host.as_deref().unwrap_or("mongo"),
            port(self.port.as_deref(), 27017, "DB_PORT")?,
            database,
            self.username.as_deref(),
            self.password.as_deref(),
            "DB_HOST",
        )?;
        let mut url = validate_url(&url, &["mongodb"], "MongoDB connection")?;
        {
            let mut query = url.query_pairs_mut();
            if self.username.is_some() {
                query.append_pair("authSource", auth_database);
            }
            if let Some(replica_set) = &self.replica_set {
                query.append_pair("replicaSet", replica_set);
            }
            if let Some(value) = &self.direct_connection {
                query.append_pair("directConnection", parse_bool(value, "DB_DIRECT_CONNECTION")?);
            }
            if let Some(value) = &self.tls {
                query.append_pair("tls", parse_bool(value, "DB_TLS")?);
            }
        }
        Ok(url.into())
    }
}

fn parse_bool(value: &str, name: &str) -> io::Result<&'static str> {
    if value == "1" || value.eq_ignore_ascii_case("true") {
        Ok("true")
    } else if value == "0" || value.eq_ignore_ascii_case("false") {
        Ok("false")
    } else {
        Err(invalid(&format!("{name} must be true or false")))
    }
}

fn validate_mongo_database(value: &str, name: &str) -> io::Result<()> {
    if value.is_empty()
        || value.len() > 63
        || value.chars().any(|c| c.is_control() || c.is_whitespace() || "/\\.\"$*<>:|?".contains(c))
    {
        return Err(invalid(&format!("{name} is not a valid MongoDB database name")));
    }
    Ok(())
}

/// Create the parent directory of a new SQLite file.
pub(crate) fn prepare_sqlite(url: &str) -> io::Result<()> {
    let Some(rest) = url
        .strip_prefix("sqlite://")
        .or_else(|| url.strip_prefix("sqlite:"))
    else {
        return Ok(());
    };
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    if path == ":memory:"
        || !url::form_urlencoded::parse(query.as_bytes())
            .any(|(key, value)| key == "mode" && value == "rwc")
    {
        return Ok(());
    }
    let path = percent_decode_str(path)
        .decode_utf8()
        .map_err(|_| invalid("SQLite database path must be valid UTF-8"))?;
    if let Some(parent) = Path::new(path.as_ref())
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_orm::Database;

    #[test]
    fn sqlite_is_the_default_and_legacy_settings_cannot_select_a_database() {
        assert_eq!(
            DatabaseSettings::default().url().unwrap(),
            "sqlite:data/app.db?mode=rwc"
        );
        let legacy = DatabaseSettings {
            legacy_url_configured: true,
            ..Default::default()
        };
        assert!(legacy.url().unwrap_err().to_string().contains("DB_DRIVER"));
        let selected = DatabaseSettings {
            driver: Some("sqlite".into()),
            database: Some(":memory:".into()),
            ..legacy
        };
        assert_eq!(selected.url().unwrap(), "sqlite::memory:");
        let old_driver = DatabaseSettings {
            legacy_driver: Some("postgres".into()),
            ..Default::default()
        };
        assert!(old_driver.url().unwrap_err().to_string().contains("DB_CONNECTION"));
        let conflict = DatabaseSettings {
            driver: Some("sqlite".into()),
            ..old_driver
        };
        assert!(conflict.url().unwrap_err().to_string().contains("disagree"));
        let matching = DatabaseSettings {
            driver: Some("postgresql".into()),
            ..conflict
        };
        assert!(matching.url().unwrap().starts_with("postgres://"));
    }

    #[test]
    fn network_drivers_encode_credentials_and_database_names() {
        for driver in ["postgres", "postgresql", "mysql", "mariadb"] {
            let settings = DatabaseSettings {
                driver: Some(driver.into()),
                host: Some("db".into()),
                port: Some("4567".into()),
                database: Some("a/b?#".into()),
                username: Some("a%2Fb@c".into()),
                password: Some("p@ss:/?#%2F".into()),
                ..Default::default()
            };
            let url = url::Url::parse(&settings.url().unwrap()).unwrap();
            assert_eq!(url.host_str(), Some("db"));
            assert_eq!(url.port(), Some(4567));
            assert_eq!(url.username(), "a%252Fb%40c");
            assert_eq!(url.password(), Some("p%40ss%3A%2F%3F%23%252F"));
            assert_eq!(url.path(), "/a%2Fb%3F%23");
            let scheme = if driver.starts_with("post") {
                "postgres"
            } else {
                "mysql"
            };
            assert_eq!(url.scheme(), scheme);
        }
    }

    #[test]
    fn invalid_config_does_not_expose_credentials() {
        let settings = DatabaseSettings {
            driver: Some("postgres".into()),
            host: Some("[invalid".into()),
            password: Some("secret".into()),
            ..Default::default()
        };
        let message = settings.url().unwrap_err().to_string();
        assert!(message.contains("DB_HOST"));
        assert!(!message.contains("secret"));
        let settings = DatabaseSettings {
            driver: Some("mysql".into()),
            port: Some("0".into()),
            ..Default::default()
        };
        assert!(settings.url().unwrap_err().to_string().contains("DB_PORT"));
        let settings = DatabaseSettings {
            driver: Some("oracle".into()),
            ..Default::default()
        };
        assert!(
            settings
                .url()
                .unwrap_err()
                .to_string()
                .contains("DB_DRIVER")
        );
    }

    #[test]
    fn mongodb_uses_separate_credentials_and_topology_settings() {
        let settings = DatabaseSettings {
            driver: Some("mongodb".into()),
            host: Some("mongo".into()),
            database: Some("app".into()),
            username: Some("app@user".into()),
            password: Some("p@ss:/?#%2F".into()),
            auth_database: Some("admin".into()),
            replica_set: Some("rs0".into()),
            direct_connection: Some("true".into()),
            tls: Some("false".into()),
            ..Default::default()
        };
        let url = url::Url::parse(&settings.url().unwrap()).unwrap();
        assert_eq!(url.scheme(), "mongodb");
        assert_eq!(url.host_str(), Some("mongo"));
        assert_eq!(url.port(), Some(27017));
        assert_eq!(url.username(), "app%40user");
        assert_eq!(url.password(), Some("p%40ss%3A%2F%3F%23%252F"));
        let query: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(query.get("authSource").map(|v| v.as_ref()), Some("admin"));
        assert_eq!(query.get("replicaSet").map(|v| v.as_ref()), Some("rs0"));
        assert_eq!(query.get("directConnection").map(|v| v.as_ref()), Some("true"));
        assert_eq!(query.get("tls").map(|v| v.as_ref()), Some("false"));

        let invalid = DatabaseSettings {
            password: None,
            ..settings
        };
        assert!(invalid.url().unwrap_err().to_string().contains("DB_PASSWORD"));
        let invalid = DatabaseSettings {
            driver: Some("mongo".into()),
            database: Some("bad/name".into()),
            ..Default::default()
        };
        assert!(invalid.url().unwrap_err().to_string().contains("DB_DATABASE"));
    }

    #[actix_web::test]
    async fn mongodb_driver_accepts_the_constructed_urls() {
        for settings in [
            DatabaseSettings {
                driver: Some("mongodb".into()),
                ..Default::default()
            },
            DatabaseSettings {
                driver: Some("mongodb".into()),
                username: Some("app@user".into()),
                password: Some("p@ss:/?#%2F".into()),
                replica_set: Some("rs0".into()),
                direct_connection: Some("TRUE".into()),
                tls: Some("false".into()),
                ..Default::default()
            },
        ] {
            mongodb::options::ClientOptions::parse(settings.url().unwrap())
                .await
                .unwrap();
        }
    }

    #[actix_web::test]
    async fn sqlite_creates_nested_paths_with_reserved_characters() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("app?#%.db");
        let settings = DatabaseSettings {
            driver: Some("sqlite".into()),
            database: Some(path.to_str().unwrap().into()),
            ..Default::default()
        };
        let url = settings.url().unwrap();
        prepare_sqlite(&url).unwrap();
        let db = Database::connect(&url).await.unwrap();
        db.ping().await.unwrap();
        assert!(path.is_file());
    }
}
