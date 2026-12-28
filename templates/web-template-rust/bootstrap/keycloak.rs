use crate::config::keycloak::KeycloakSettings;
use crate::shared::keycloak::KeycloakService;

/// Discover the Keycloak provider using validated `KEYCLOAK_*` settings.
pub async fn configure() -> Result<KeycloakService, Box<dyn std::error::Error>> {
    Ok(KeycloakService::new(KeycloakSettings::from_env()?.config()?).await?)
}
