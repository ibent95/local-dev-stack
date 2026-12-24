//! `KEYCLOAK_*` settings: validate the OIDC client configuration.

use std::{io, time::Duration};

use url::Url;

use crate::shared::keycloak::KeycloakConfig;

use super::{boolean, invalid, setting, validate_url};

#[derive(Default)]
pub(crate) struct KeycloakSettings {
    issuer: Option<String>,
    internal_issuer: Option<String>,
    client_id: Option<String>,
    client_secret: Option<String>,
    redirect_uri: Option<String>,
    post_logout_redirect_uri: Option<String>,
    allow_insecure_http: Option<String>,
    session_ttl_seconds: Option<String>,
    timeout_seconds: Option<String>,
}

impl KeycloakSettings {
    pub(crate) fn from_env() -> io::Result<Self> {
        Ok(Self {
            issuer: setting("KEYCLOAK_ISSUER")?,
            internal_issuer: setting("KEYCLOAK_INTERNAL_ISSUER")?,
            client_id: setting("KEYCLOAK_CLIENT_ID")?,
            client_secret: setting("KEYCLOAK_CLIENT_SECRET")?,
            redirect_uri: setting("KEYCLOAK_REDIRECT_URI")?,
            post_logout_redirect_uri: setting("KEYCLOAK_POST_LOGOUT_REDIRECT_URI")?,
            allow_insecure_http: setting("KEYCLOAK_ALLOW_INSECURE_HTTP")?,
            session_ttl_seconds: setting("KEYCLOAK_SESSION_TTL_SECONDS")?,
            timeout_seconds: setting("KEYCLOAK_TIMEOUT_SECONDS")?,
        })
    }

    pub(crate) fn config(self) -> io::Result<KeycloakConfig> {
        let allow_http = boolean(
            self.allow_insecure_http.as_deref(),
            "KEYCLOAK_ALLOW_INSECURE_HTTP",
        )?;
        let issuer = endpoint(required(self.issuer, "KEYCLOAK_ISSUER")?, "KEYCLOAK_ISSUER", allow_http)?;
        let internal_issuer = match self.internal_issuer {
            Some(url) => endpoint(url, "KEYCLOAK_INTERNAL_ISSUER", allow_http)?,
            None => issuer.clone(),
        };
        for (url, name) in [
            (&issuer, "KEYCLOAK_ISSUER"),
            (&internal_issuer, "KEYCLOAK_INTERNAL_ISSUER"),
        ] {
            if url.path() == "/" || url.path().ends_with('/') {
                return Err(invalid(&format!("{name} must be a realm issuer without a trailing slash")));
            }
        }
        let client_id = required(self.client_id, "KEYCLOAK_CLIENT_ID")?;
        if client_id.trim().is_empty() || client_id.len() > 256 {
            return Err(invalid("KEYCLOAK_CLIENT_ID must be nonempty and at most 256 bytes"));
        }
        if self.client_secret.as_ref().is_some_and(|secret| secret.trim().is_empty()) {
            return Err(invalid("KEYCLOAK_CLIENT_SECRET must not be blank"));
        }
        let redirect_uri = endpoint(
            required(self.redirect_uri, "KEYCLOAK_REDIRECT_URI")?,
            "KEYCLOAK_REDIRECT_URI",
            allow_http,
        )?;
        if redirect_uri.path() != "/auth/callback" {
            return Err(invalid("KEYCLOAK_REDIRECT_URI must end in /auth/callback"));
        }
        let post_logout_redirect_uri = match self.post_logout_redirect_uri {
            Some(url) => endpoint(url, "KEYCLOAK_POST_LOGOUT_REDIRECT_URI", allow_http)?,
            None => redirect_uri.join("/").map_err(|_| invalid("invalid logout redirect"))?,
        };
        if post_logout_redirect_uri.origin() != redirect_uri.origin() {
            return Err(invalid(
                "KEYCLOAK_POST_LOGOUT_REDIRECT_URI must have the callback's origin",
            ));
        }
        let session_ttl = seconds(self.session_ttl_seconds.as_deref(), 3600, 60, 86400, "KEYCLOAK_SESSION_TTL_SECONDS")?;
        let timeout = seconds(self.timeout_seconds.as_deref(), 10, 1, 60, "KEYCLOAK_TIMEOUT_SECONDS")?;
        if allow_http {
            log::warn!("Keycloak HTTP is explicitly allowed; use it only on a trusted development network");
        }
        Ok(KeycloakConfig {
            issuer,
            internal_issuer,
            client_id,
            client_secret: self.client_secret,
            redirect_uri,
            post_logout_redirect_uri,
            session_ttl,
            timeout,
        })
    }
}

fn required(value: Option<String>, name: &str) -> io::Result<String> {
    value.filter(|value| !value.is_empty())
        .ok_or_else(|| invalid(&format!("{name} is required for AUTH_DRIVER=keycloak")))
}

fn endpoint(value: String, name: &str, allow_http: bool) -> io::Result<Url> {
    let url = validate_url(&value, &["https", "http"], name)?;
    if url.host_str().is_none_or(str::is_empty)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.port() == Some(0)
    {
        return Err(invalid(&format!("{name} must be a URL without credentials, query, or fragment")));
    }
    if url.scheme() == "http" && !allow_http {
        return Err(invalid(
            "Keycloak HTTP requires KEYCLOAK_ALLOW_INSECURE_HTTP=true for development",
        ));
    }
    Ok(url)
}

fn seconds(value: Option<&str>, default: u64, min: u64, max: u64, name: &str) -> io::Result<Duration> {
    let seconds = value.unwrap_or("").parse::<u64>().ok().or_else(|| value.is_none().then_some(default))
        .filter(|seconds| (min..=max).contains(seconds))
        .ok_or_else(|| invalid(&format!("{name} must be from {min} to {max}")))?;
    Ok(Duration::from_secs(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid() -> KeycloakSettings {
        KeycloakSettings {
            issuer: Some("https://auth.example.test/realms/app".into()),
            client_id: Some("web".into()),
            redirect_uri: Some("https://app.example.test/auth/callback".into()),
            ..Default::default()
        }
    }

    #[test]
    fn keycloak_requires_valid_urls_and_explicit_insecure_http() {
        let config = valid().config().unwrap();
        assert_eq!(config.post_logout_redirect_uri.as_str(), "https://app.example.test/");
        assert!(KeycloakSettings::default().config().is_err());
        assert!(KeycloakSettings {
            issuer: Some("http://auth.example.test/realms/app".into()), ..valid()
        }.config().is_err());
        assert!(KeycloakSettings {
            internal_issuer: Some("http://keycloak:8080/realms/app".into()),
            allow_insecure_http: Some("true".into()), ..valid()
        }.config().is_ok());
        assert!(KeycloakSettings {
            issuer: Some("https://user:secret@auth.example.test/realms/app".into()), ..valid()
        }.config().is_err());
        assert!(KeycloakSettings {
            issuer: Some("https://auth.example.test/realms/app/".into()), ..valid()
        }.config().is_err());
        assert!(KeycloakSettings {
            redirect_uri: Some("https://app.example.test/other".into()), ..valid()
        }.config().is_err());
        assert!(KeycloakSettings {
            post_logout_redirect_uri: Some("https://other.example.test/".into()), ..valid()
        }.config().is_err());
        assert!(KeycloakSettings {
            session_ttl_seconds: Some("0".into()), ..valid()
        }.config().is_err());
    }
}
