use std::fmt;

use actix_web::http::StatusCode;
use actix_web::{HttpResponse, ResponseError};

use crate::shared::{
    cache::CacheError, keycloak::KeycloakError, ldap::LdapServiceError, storage::StorageError,
};

/// One error type for the whole app. Handlers use `?`, and `ResponseError`
/// turns it into the right HTTP status.
#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    ServiceUnavailable(String),
    /// An unexpected failure; the detail is logged, never returned.
    Internal(String),
    Template(askama::Error),
    Db(sea_orm::DbErr),
    Mongo(mongodb::error::Error),
    Cache(CacheError),
    Redis(redis::RedisError),
    Storage(StorageError),
    Auth(auth_framework::errors::AuthError),
    Keycloak(KeycloakError),
    Ldap(LdapServiceError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadRequest(message) => write!(f, "{message}"),
            Self::Unauthorized(message) => write!(f, "{message}"),
            Self::Forbidden(message) => write!(f, "{message}"),
            Self::NotFound(message) => write!(f, "{message}"),
            Self::ServiceUnavailable(message) => write!(f, "{message}"),
            Self::Internal(message) => write!(f, "internal error: {message}"),
            Self::Template(err) => write!(f, "template error: {err}"),
            Self::Db(err) => write!(f, "database error: {err}"),
            Self::Mongo(err) => write!(f, "MongoDB error: {err}"),
            Self::Cache(err) => write!(f, "cache error: {err}"),
            Self::Redis(err) => write!(f, "redis error: {err}"),
            Self::Storage(err) => write!(f, "storage error: {err}"),
            Self::Auth(err) => write!(f, "auth error: {err}"),
            Self::Keycloak(err) => write!(f, "{err}"),
            Self::Ldap(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<askama::Error> for AppError {
    fn from(err: askama::Error) -> Self {
        Self::Template(err)
    }
}

impl From<sea_orm::DbErr> for AppError {
    fn from(err: sea_orm::DbErr) -> Self {
        Self::Db(err)
    }
}

impl From<redis::RedisError> for AppError {
    fn from(err: redis::RedisError) -> Self {
        Self::Redis(err)
    }
}

impl From<mongodb::error::Error> for AppError {
    fn from(err: mongodb::error::Error) -> Self {
        Self::Mongo(err)
    }
}

impl From<CacheError> for AppError {
    fn from(err: CacheError) -> Self {
        Self::Cache(err)
    }
}

impl From<StorageError> for AppError {
    fn from(err: StorageError) -> Self {
        Self::Storage(err)
    }
}

impl From<auth_framework::errors::AuthError> for AppError {
    fn from(err: auth_framework::errors::AuthError) -> Self {
        Self::Auth(err)
    }
}

impl From<KeycloakError> for AppError {
    fn from(err: KeycloakError) -> Self {
        Self::Keycloak(err)
    }
}

impl From<LdapServiceError> for AppError {
    fn from(err: LdapServiceError) -> Self {
        Self::Ldap(err)
    }
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Storage(StorageError::InvalidKey) => StatusCode::BAD_REQUEST,
            Self::Keycloak(KeycloakError::InvalidFlow) => StatusCode::BAD_REQUEST,
            Self::Keycloak(KeycloakError::Rejected) => StatusCode::UNAUTHORIZED,
            Self::Keycloak(KeycloakError::Unavailable) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal(_)
            | Self::Template(_)
            | Self::Db(_)
            | Self::Mongo(_)
            | Self::Cache(_)
            | Self::Redis(_)
            | Self::Storage(_)
            | Self::Auth(_)
            | Self::Keycloak(_)
            | Self::Ldap(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        match self {
            Self::BadRequest(message) => HttpResponse::BadRequest().body(message.clone()),
            Self::Unauthorized(message) => HttpResponse::Unauthorized().body(message.clone()),
            Self::Forbidden(message) => HttpResponse::Forbidden().body(message.clone()),
            Self::NotFound(message) => HttpResponse::NotFound().body(message.clone()),
            Self::ServiceUnavailable(message) => {
                log::error!("{self}");
                HttpResponse::ServiceUnavailable().body(message.clone())
            }
            Self::Storage(StorageError::InvalidKey) => {
                HttpResponse::BadRequest().body("invalid storage key")
            }
            Self::Keycloak(KeycloakError::InvalidFlow) => {
                HttpResponse::BadRequest().body("invalid or expired login")
            }
            Self::Keycloak(KeycloakError::Rejected) => {
                HttpResponse::Unauthorized().body("authentication failed")
            }
            error @ Self::Keycloak(KeycloakError::Unavailable) => {
                log::error!("{error}");
                HttpResponse::ServiceUnavailable().body("authentication provider unavailable")
            }
            error => {
                log::error!("{error}");
                HttpResponse::InternalServerError().body("internal server error")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AppError;
    use actix_web::body::to_bytes;
    use actix_web::http::StatusCode;
    use actix_web::ResponseError;

    async fn body_text(error: AppError) -> String {
        let body = to_bytes(error.error_response().into_body()).await.unwrap();
        String::from_utf8(body.to_vec()).unwrap()
    }

    #[actix_web::test]
    async fn explicit_client_errors_keep_their_status_and_message() {
        let unauthorized = AppError::Unauthorized("login required".into());
        assert_eq!(unauthorized.status_code(), StatusCode::UNAUTHORIZED);
        assert_eq!(body_text(unauthorized).await, "login required");

        let forbidden = AppError::Forbidden("admin role required".into());
        assert_eq!(forbidden.status_code(), StatusCode::FORBIDDEN);
        assert_eq!(body_text(forbidden).await, "admin role required");

        let unavailable = AppError::ServiceUnavailable("try later".into());
        assert_eq!(unavailable.status_code(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body_text(unavailable).await, "try later");
    }

    #[actix_web::test]
    async fn internal_errors_log_details_but_return_a_generic_body() {
        let error = AppError::Internal("connection string leaked".into());
        assert_eq!(error.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
        assert!(error.to_string().contains("connection string leaked"));
        assert_eq!(body_text(error).await, "internal server error");
    }
}
