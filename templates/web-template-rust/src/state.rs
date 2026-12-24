use std::sync::Arc;

use auth_framework::AuthFramework;

use crate::config::app::Environment;
use crate::shared::{
    cache::Cache, database::AppDatabase, keycloak::KeycloakService, ldap::LdapService,
    redis::RedisService, search::SearchService, storage::Storage,
};

/// Shared application state, registered once as `web::Data<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub db: AppDatabase,
    pub cache: Cache,
    pub redis: Option<RedisService>,
    pub storage: Storage,
    pub auth: Option<Arc<AuthFramework>>,
    pub keycloak: Option<Arc<KeycloakService>>,
    pub ldap: Option<LdapService>,
    /// Optional Meilisearch client; `None` when `MEILISEARCH_*` is unset.
    pub search: Option<SearchService>,
    pub hostname: String,
    /// The `APP_ENV` this process was started with.
    pub environment: Environment,
    /// Whether verbose errors are allowed (`APP_DEBUG`).
    pub debug: bool,
}
