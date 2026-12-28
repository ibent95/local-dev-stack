//! `STORAGE_*` and `AWS_*` settings: describe the local or S3 backend.

use std::io;

use super::{invalid, setting, validate_url};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum StorageConfig {
    Local {
        root: String,
    },
    S3 {
        bucket: String,
        region: String,
        endpoint: Option<String>,
        access_key: String,
        secret_key: String,
        token: Option<String>,
    },
}

#[derive(Default)]
pub(crate) struct StorageSettings {
    driver: Option<String>,
    legacy_driver: Option<String>,
}

impl StorageSettings {
    pub(crate) fn from_env() -> io::Result<Self> {
        Ok(Self {
            driver: setting("STORAGE_DRIVER")?,
            legacy_driver: setting("STORAGE_DISK")?,
        })
    }

    pub(crate) fn storage(self) -> io::Result<StorageConfig> {
        match resolve_driver(self.driver.as_deref(), self.legacy_driver.as_deref())? {
            StorageDriver::Local => {
                let root = setting("STORAGE_ROOT")?.unwrap_or_else(|| "data/storage".into());
                Ok(StorageConfig::Local { root })
            }
            StorageDriver::S3 => Ok(StorageConfig::S3 {
                bucket: required("AWS_BUCKET")?,
                region: setting("AWS_DEFAULT_REGION")?.unwrap_or_else(|| "us-east-1".into()),
                endpoint: setting("AWS_ENDPOINT_URL")?,
                access_key: required("AWS_ACCESS_KEY_ID")?,
                secret_key: required("AWS_SECRET_ACCESS_KEY")?,
                token: setting("AWS_SESSION_TOKEN")?,
            }),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum StorageDriver {
    Local,
    S3,
}

fn resolve_driver(driver: Option<&str>, legacy: Option<&str>) -> io::Result<StorageDriver> {
    let driver = match (driver, legacy) {
        (None, Some(_)) => {
            return Err(invalid(
                "STORAGE_DISK was renamed; set STORAGE_DRIVER to its previous value",
            ));
        }
        (Some(driver), Some(old)) if !driver.eq_ignore_ascii_case(old) => {
            return Err(invalid(
                "STORAGE_DRIVER and legacy STORAGE_DISK disagree; remove STORAGE_DISK",
            ));
        }
        (Some(driver), _) => driver,
        (None, None) => "local",
    };
    match driver.to_ascii_lowercase().as_str() {
        "local" => Ok(StorageDriver::Local),
        "s3" => Ok(StorageDriver::S3),
        _ => Err(invalid("STORAGE_DRIVER must be local or s3")),
    }
}

fn required(name: &str) -> io::Result<String> {
    setting(name)?.ok_or_else(|| invalid(&format!("{name} is required for S3 storage")))
}

/// Accept only an HTTP(S) endpoint without credentials, query, or fragment.
pub(crate) fn validate_endpoint(endpoint: &str) -> io::Result<()> {
    let parsed = validate_url(endpoint, &["http", "https"], "AWS_ENDPOINT_URL")?;
    if parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(invalid(
            "AWS_ENDPOINT_URL must be an HTTP(S) URL without credentials, query, or fragment",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(driver: Option<&str>, legacy: Option<&str>) -> StorageSettings {
        StorageSettings {
            driver: driver.map(str::to_owned),
            legacy_driver: legacy.map(str::to_owned),
        }
    }

    #[test]
    fn storage_driver_migration_does_not_silently_change_backends() {
        assert!(resolve_driver(None, None).unwrap() == StorageDriver::Local);
        assert!(resolve_driver(None, Some("s3")).unwrap_err().to_string().contains("STORAGE_DISK"));
        assert!(resolve_driver(Some("local"), Some("s3")).unwrap_err().to_string().contains("disagree"));
        assert_eq!(resolve_driver(Some("S3"), Some("s3")).unwrap(), StorageDriver::S3);
        assert!(resolve_driver(Some("unknown"), None).unwrap_err().to_string().contains("STORAGE_DRIVER"));
    }

    #[test]
    fn local_storage_uses_a_relative_root_by_default() {
        assert_eq!(
            settings(None, None).storage().unwrap(),
            StorageConfig::Local { root: "data/storage".into() }
        );
    }

    #[test]
    fn s3_settings_require_credentials_but_not_an_endpoint() {
        assert!(settings(Some("s3"), None).storage().is_err());
        assert_eq!(
            settings(Some("s3"), Some("S3")).storage().unwrap_err().to_string(),
            "AWS_BUCKET is required for S3 storage"
        );
    }

    #[test]
    fn endpoints_are_validated_without_revealing_credentials() {
        assert!(validate_endpoint("http://host:9000").is_ok());
        let err = validate_endpoint("http://user:secret@host").unwrap_err().to_string();
        assert!(err.contains("AWS_ENDPOINT_URL"));
        assert!(!err.contains("secret"));
        assert!(validate_endpoint("ftp://host").is_err());
        assert!(validate_endpoint("http://host/?a=1").is_err());
    }
}
