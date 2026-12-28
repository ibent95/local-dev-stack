use askama::Template;
use serde::Serialize;

use crate::shared::keycloak::UserSession;

/// The complete set of values exposed to the landing page.
#[derive(Serialize, Template)]
#[template(path = "index.html")]
pub struct GreetResponse<'a> {
    pub hostname: &'a str,
    pub name: &'a str,
    pub greeting: Option<&'a str>,
    #[serde(skip_serializing)]
    pub keycloak_enabled: bool,
    #[serde(skip_serializing)]
    pub auth_name: Option<&'a str>,
    #[serde(skip_serializing)]
    pub logout_token: &'a str,
}

impl<'a> GreetResponse<'a> {
    pub fn new(hostname: &'a str, name: Option<&'a str>) -> Self {
        Self {
            hostname,
            name: name.unwrap_or(""),
            greeting: name,
            keycloak_enabled: false,
            auth_name: None,
            logout_token: "",
        }
    }

    pub fn with_keycloak(mut self, enabled: bool, session: Option<&'a UserSession>) -> Self {
        self.keycloak_enabled = enabled;
        if let Some(session) = session {
            self.auth_name = Some(&session.name);
            self.logout_token = &session.logout_token;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::GreetResponse;

    #[test]
    fn response_contains_only_the_exposed_fields() {
        let response = GreetResponse::new("host", Some("Ada"));
        assert_eq!(
            serde_json::to_value(response).unwrap(),
            serde_json::json!({"hostname": "host", "name": "Ada", "greeting": "Ada"})
        );
    }
}
