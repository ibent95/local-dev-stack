use serde::Serialize;

use crate::shared::keycloak::UserSession;

#[derive(Serialize)]
pub struct AuthResponse<'a> {
    pub subject: &'a str,
    pub name: &'a str,
    #[serde(skip_serializing_if = "slice_is_empty")]
    pub roles: &'a [String],
}

fn slice_is_empty<T>(values: &[T]) -> bool {
    values.is_empty()
}

impl<'a> From<&'a UserSession> for AuthResponse<'a> {
    fn from(session: &'a UserSession) -> Self {
        Self {
            subject: &session.subject,
            name: &session.name,
            roles: &session.roles,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AuthResponse;
    use crate::shared::keycloak::UserSession;

    #[test]
    fn exposes_only_subject_name_and_roles() {
        let session = UserSession {
            subject: "subject-1".into(),
            name: "Ada".into(),
            logout_token: "secret-token".into(),
            roles: vec!["admin".into()],
        };
        let value = serde_json::to_value(AuthResponse::from(&session)).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"subject": "subject-1", "name": "Ada", "roles": ["admin"]})
        );
    }
}
