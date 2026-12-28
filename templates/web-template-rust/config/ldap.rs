//! `LDAP_*` settings: validate the optional directory parameters.

use std::{io, time::Duration};

use super::{boolean, invalid, setting, validate_url};

pub(crate) struct LdapConnection {
    pub(crate) url: String,
    pub(crate) starttls: bool,
    pub(crate) timeout: Duration,
    pub(crate) bind: Option<(String, String)>,
}

#[derive(Default)]
pub(crate) struct LdapSettings {
    enabled: Option<String>,
    url: Option<String>,
    starttls: Option<String>,
    allow_insecure: Option<String>,
    bind_dn: Option<String>,
    bind_password: Option<String>,
    timeout_seconds: Option<String>,
}

impl LdapSettings {
    pub(crate) fn from_env() -> io::Result<Self> {
        Ok(Self {
            enabled: setting("LDAP_ENABLED")?,
            url: setting("LDAP_URL")?,
            starttls: setting("LDAP_STARTTLS")?,
            allow_insecure: setting("LDAP_ALLOW_INSECURE")?,
            bind_dn: setting("LDAP_BIND_DN")?,
            bind_password: setting("LDAP_BIND_PASSWORD")?,
            timeout_seconds: setting("LDAP_TIMEOUT_SECONDS")?,
        })
    }

    pub(crate) fn connection(self) -> io::Result<Option<LdapConnection>> {
        if !boolean(self.enabled.as_deref(), "LDAP_ENABLED")? {
            return Ok(None);
        }
        let url = self.url.ok_or_else(|| invalid("LDAP_URL is required when LDAP_ENABLED is true"))?;
        let parsed = validate_url(&url, &["ldap", "ldaps"], "LDAP_URL")?;
        if parsed.host_str().is_none_or(str::is_empty)
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || !matches!(parsed.path(), "" | "/")
            || parsed.query().is_some()
            || parsed.fragment().is_some()
            || parsed.port() == Some(0)
        {
            return Err(invalid(
                "LDAP_URL must contain only an LDAP(S) host and optional nonzero port, without credentials",
            ));
        }
        let starttls = boolean(self.starttls.as_deref(), "LDAP_STARTTLS")?;
        let allow_insecure = boolean(self.allow_insecure.as_deref(), "LDAP_ALLOW_INSECURE")?;
        if parsed.scheme() == "ldaps" && starttls {
            return Err(invalid("LDAP_STARTTLS requires an ldap:// URL, not ldaps://"));
        }
        if parsed.scheme() == "ldap" && !starttls && !allow_insecure {
            return Err(invalid(
                "LDAP requires ldaps:// or LDAP_STARTTLS=true; set LDAP_ALLOW_INSECURE=true only for development",
            ));
        }
        let bind = match (self.bind_dn, self.bind_password) {
            (None, None) => None,
            (Some(dn), Some(password)) if !dn.trim().is_empty() && !password.is_empty() => {
                Some((dn, password))
            }
            _ => return Err(invalid("LDAP_BIND_DN and LDAP_BIND_PASSWORD must both be set or both be empty")),
        };
        let timeout = self.timeout_seconds.as_deref().unwrap_or("10")
            .parse::<u64>()
            .ok()
            .filter(|seconds| (1..=3600).contains(seconds))
            .ok_or_else(|| invalid("LDAP_TIMEOUT_SECONDS must be from 1 to 3600"))?;
        if parsed.scheme() == "ldap" && !starttls {
            log::warn!("LDAP is using an explicitly allowed plaintext connection");
        }
        Ok(Some(LdapConnection {
            url,
            starttls,
            timeout: Duration::from_secs(timeout),
            bind,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::ldap::LdapService;

    fn enabled(url: &str) -> LdapSettings {
        LdapSettings { enabled: Some("true".into()), url: Some(url.into()), ..Default::default() }
    }

    #[test]
    fn ldap_requires_explicit_secure_transport_and_valid_settings() {
        assert!(LdapSettings::default().connection().unwrap().is_none());
        assert!(LdapSettings { enabled: Some("maybe".into()), ..Default::default() }.connection().is_err());
        assert!(LdapSettings { enabled: Some("true".into()), ..Default::default() }.connection().is_err());
        assert!(enabled("ldaps://ldap.example.test:636").connection().unwrap().is_some());
        assert!(enabled("ldap://ldap.example.test:389").connection().is_err());
        assert!(LdapSettings { starttls: Some("true".into()), ..enabled("ldap://ldap.example.test") }.connection().is_ok());
        assert!(LdapSettings { allow_insecure: Some("true".into()), ..enabled("ldap://ldap.example.test") }.connection().is_ok());
        assert!(LdapSettings { starttls: Some("true".into()), ..enabled("ldaps://ldap.example.test") }.connection().is_err());
        assert!(enabled("ldaps://user:secret@ldap.example.test").connection().is_err());
        assert!(enabled("ldap://:389").connection().is_err());
        assert!(enabled("ldap:///").connection().is_err());
        assert!(enabled("ldaps://ldap.example.test/dc=example").connection().is_err());
        assert!(enabled("ldap://ldap.example.test:0").connection().is_err());
        assert!(LdapSettings { bind_dn: Some("cn=service".into()), ..enabled("ldaps://ldap.example.test") }.connection().is_err());
        assert!(LdapSettings { bind_password: Some("secret".into()), ..enabled("ldaps://ldap.example.test") }.connection().is_err());
        assert!(LdapSettings { timeout_seconds: Some("0".into()), ..enabled("ldaps://ldap.example.test") }.connection().is_err());
        assert!(LdapSettings { timeout_seconds: Some("3601".into()), ..enabled("ldaps://ldap.example.test") }.connection().is_err());
    }

    fn build_service(connection: LdapConnection) -> LdapService {
        LdapService::new(
            connection.url,
            connection.starttls,
            connection.timeout,
            connection.bind,
        )
    }

    #[actix_web::test]
    #[ignore = "requires an isolated LDAP server with a test account"]
    async fn isolated_directory_bind_and_search() {
        let url = std::env::var("LDS_TEST_LDAP_URL").expect("set LDS_TEST_LDAP_URL");
        let base = std::env::var("LDS_TEST_LDAP_BASE").expect("set LDS_TEST_LDAP_BASE");
        let dn = std::env::var("LDS_TEST_LDAP_BIND_DN").expect("set LDS_TEST_LDAP_BIND_DN");
        let password = std::env::var("LDS_TEST_LDAP_BIND_PASSWORD").expect("set LDS_TEST_LDAP_BIND_PASSWORD");
        let service = build_service(LdapSettings {
            allow_insecure: Some("true".into()),
            bind_dn: Some(dn.clone()),
            bind_password: Some(password),
            ..enabled(&url)
        }.connection().unwrap().unwrap());
        service.probe().await.unwrap();
        let mut ldap = service.connect().await.unwrap();
        let filter = format!("(uid={})", ldap3::ldap_escape("admin"));
        let (entries, _) = ldap.with_timeout(service.timeout())
            .search(&base, ldap3::Scope::Subtree, &filter, vec!["uid"])
            .await.unwrap().success().unwrap();
        assert_eq!(entries.len(), 1);
        ldap.with_timeout(service.timeout()).unbind().await.unwrap();

        let invalid = build_service(LdapSettings {
            allow_insecure: Some("true".into()),
            bind_dn: Some(dn),
            bind_password: Some("incorrect-password".into()),
            ..enabled(&url)
        }.connection().unwrap().unwrap());
        assert!(invalid.probe().await.is_err());
    }
}
