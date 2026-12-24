//! `AUTH_*` settings: choose the single authentication driver.

use std::io;

use super::{boolean, invalid, setting};

#[derive(Default)]
pub(crate) struct AuthSettings {
    enabled: Option<String>,
    driver: Option<String>,
    secret: Option<String>,
}

pub(crate) enum Selection {
    Disabled,
    Framework(String),
    Keycloak,
}

impl AuthSettings {
    pub(crate) fn from_env() -> io::Result<Self> {
        Ok(Self {
            enabled: setting("AUTH_ENABLED")?,
            driver: setting("AUTH_DRIVER")?,
            secret: setting("AUTH_SECRET")?,
        })
    }

    pub(crate) fn selection(self) -> io::Result<Selection> {
        if !boolean(self.enabled.as_deref(), "AUTH_ENABLED")? {
            return Ok(Selection::Disabled);
        }
        let driver = self.driver.as_deref().unwrap_or("auth-framework").to_ascii_lowercase();
        match driver.as_str() {
            "auth-framework" => {
                let secret = self.secret.ok_or_else(|| {
                    invalid("AUTH_SECRET is required for AUTH_DRIVER=auth-framework")
                })?;
                if secret.len() < 32 || secret.trim().is_empty() {
                    return Err(invalid("AUTH_SECRET must contain at least 32 bytes"));
                }
                Ok(Selection::Framework(secret))
            }
            "keycloak" => Ok(Selection::Keycloak),
            _ => Err(invalid("AUTH_DRIVER must be auth-framework or keycloak")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_is_opt_in_and_selects_one_driver() {
        assert!(matches!(AuthSettings::default().selection().unwrap(), Selection::Disabled));
        assert!(AuthSettings { enabled: Some("perhaps".into()), ..Default::default() }.selection().is_err());
        assert!(AuthSettings { enabled: Some("true".into()), ..Default::default() }.selection().is_err());
        assert!(AuthSettings {
            enabled: Some("1".into()),
            secret: Some("short".into()),
            ..Default::default()
        }.selection().is_err());
        assert!(AuthSettings {
            enabled: Some("true".into()),
            secret: Some(" ".repeat(32)),
            ..Default::default()
        }.selection().is_err());
        assert!(matches!(AuthSettings {
            enabled: Some("true".into()),
            driver: Some("keycloak".into()),
            ..Default::default()
        }.selection().unwrap(), Selection::Keycloak));
        assert!(AuthSettings {
            enabled: Some("true".into()),
            driver: Some("unknown".into()),
            ..Default::default()
        }.selection().is_err());
    }
}
