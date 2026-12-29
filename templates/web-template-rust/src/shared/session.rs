//! Session lookup and authorization helpers shared by handlers.
//!
//! Handlers resolve the Keycloak session through these helpers instead of
//! reading the cookie themselves, so disabled auth, anonymous visitors and
//! missing roles always map to the same HTTP errors.

use actix_web::http::header;
use actix_web::{HttpRequest, HttpResponse};

use crate::error::AppError;
use crate::shared::keycloak::{KeycloakService, UserSession};
use crate::state::AppState;

/// Load the Keycloak session from the session cookie, if any. Without
/// Keycloak every request is anonymous; cache failures still propagate.
pub async fn optional_session(
    request: &HttpRequest,
    state: &AppState,
) -> Result<Option<UserSession>, AppError> {
    let Some(keycloak) = state.keycloak.as_deref() else {
        return Ok(None);
    };
    let cookie = request.cookie_0_18(KeycloakService::session_cookie_name());
    keycloak
        .session(&state.cache, cookie.as_ref().map(|cookie| cookie.value()))
        .await
        .map_err(AppError::from)
}

/// Require a signed-in Keycloak session: 404 when auth is disabled, 401
/// otherwise.
pub async fn require_session(
    request: &HttpRequest,
    state: &AppState,
) -> Result<UserSession, AppError> {
    if state.keycloak.is_none() {
        return Err(AppError::NotFound("auth is disabled".into()));
    }
    optional_session(request, state)
        .await?
        .ok_or_else(|| AppError::Unauthorized("login required".into()))
}

/// Require a signed-in session carrying the realm role `role`: 401 when
/// anonymous, 403 when the role is missing.
pub async fn require_role(
    request: &HttpRequest,
    state: &AppState,
    role: &str,
) -> Result<UserSession, AppError> {
    let session = require_session(request, state).await?;
    if session.has_role(role) {
        Ok(session)
    } else {
        Err(AppError::Forbidden(format!("{role} role required")))
    }
}

/// Page chrome derived from the current session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NavAuth {
    pub is_admin: bool,
    pub signed_in: bool,
    pub auth_enabled: bool,
    pub user_name: String,
    pub logout_token: String,
}

impl NavAuth {
    pub fn from_session(session: Option<&UserSession>) -> Self {
        let Some(session) = session else {
            return Self::default();
        };
        Self {
            is_admin: session.has_role("admin"),
            signed_in: true,
            auth_enabled: true,
            user_name: session.name.clone(),
            logout_token: session.logout_token.clone(),
        }
    }
}

/// Resolved authentication for the current request.
#[derive(Default)]
pub struct AuthContext {
    pub keycloak_enabled: bool,
    pub session: Option<UserSession>,
}

impl AuthContext {
    pub fn is_admin(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.has_role("admin"))
    }

    pub fn nav(&self) -> NavAuth {
        let mut nav = NavAuth::from_session(self.session.as_ref());
        // Anonymous public pages still offer a login link when Keycloak is on.
        nav.auth_enabled = self.keycloak_enabled;
        nav
    }
}

/// Resolve the page chrome state for any page. Without Keycloak every request
/// is anonymous.
pub async fn context(request: &HttpRequest, state: &AppState) -> Result<AuthContext, AppError> {
    Ok(AuthContext {
        keycloak_enabled: state.keycloak.is_some(),
        session: optional_session(request, state).await?,
    })
}

/// Result of guarding an admin HTML page.
pub enum AdminPageAuth {
    Session(UserSession),
    LoginRedirect(HttpResponse),
}

/// Guard an admin page: anonymous visitors are sent to the Keycloak login,
/// non-admins get 403, and disabled auth stays 404. Login currently returns to
/// `/`; carry a `next` path in the login flow when you need to return here.
pub async fn require_admin_page(
    request: &HttpRequest,
    state: &AppState,
) -> Result<AdminPageAuth, AppError> {
    if state.keycloak.is_none() {
        return Err(AppError::NotFound("auth is disabled".into()));
    }
    match optional_session(request, state).await? {
        None => Ok(AdminPageAuth::LoginRedirect(login_redirect())),
        Some(session) if session.has_role("admin") => Ok(AdminPageAuth::Session(session)),
        Some(_) => Err(AppError::Forbidden("admin role required".into())),
    }
}

fn login_redirect() -> HttpResponse {
    HttpResponse::SeeOther()
        .insert_header((header::LOCATION, "/auth/login"))
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_login_redirect_returns_to_the_login_route() {
        let response = login_redirect();
        assert_eq!(response.status(), actix_web::http::StatusCode::SEE_OTHER);
        assert_eq!(response.headers().get(header::LOCATION).unwrap(), "/auth/login");
        assert_eq!(response.headers().get(header::CACHE_CONTROL).unwrap(), "no-store");
    }

    #[test]
    fn nav_marks_admins_and_anonymous_visitors() {
        let session = UserSession {
            subject: "subject-1".into(),
            name: "Ada".into(),
            logout_token: "secret-token".into(),
            roles: vec!["admin".into()],
        };
        let nav = NavAuth::from_session(Some(&session));
        assert!(nav.is_admin && nav.signed_in && nav.auth_enabled);
        assert_eq!(nav.user_name, "Ada");
        assert_eq!(nav.logout_token, "secret-token");

        let anonymous = NavAuth::from_session(None);
        assert!(!anonymous.signed_in);
        assert!(!anonymous.is_admin);
    }
}
