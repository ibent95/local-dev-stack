use std::{sync::Arc};

use auth_framework::{AuthConfig, AuthFramework};

use crate::config::auth::{AuthSettings, Selection};
use crate::shared::keycloak::KeycloakService;

pub enum AuthService {
    Framework(Arc<AuthFramework>),
    Keycloak(Arc<KeycloakService>),
}

async fn initialize(secret: String) -> Result<Arc<AuthFramework>, Box<dyn std::error::Error>> {
    crate::shared::tls::init()?;
    let config = AuthConfig::new().secret(secret);
    let mut auth = AuthFramework::new(config);
    auth.initialize().await?;
    Ok(Arc::new(auth))
}

/// Initialize exactly one optional authentication driver.
pub async fn configure() -> Result<Option<AuthService>, Box<dyn std::error::Error>> {
    match AuthSettings::from_env()?.selection()? {
        Selection::Disabled => Ok(None),
        Selection::Framework(secret) => {
            let auth = initialize(secret).await?;
            log::warn!("Auth uses in-memory storage; accounts, sessions and tokens do not survive restart");
            Ok(Some(AuthService::Framework(auth)))
        }
        Selection::Keycloak => {
            let keycloak = super::keycloak::configure().await?;
            Ok(Some(AuthService::Keycloak(Arc::new(keycloak))))
        }
    }
}

#[cfg(test)]
mod tests {
    use auth_framework::{
        authentication::credentials::Credential, tokens::TokenManager, AuthResult,
    };

    use super::*;

    #[actix_web::test]
    async fn initialized_auth_uses_the_configured_secret_for_real_tokens() {
        let secret = "s7L#8fkQ2T_pY63dR9u1E4zABx5M0cV!";
        let auth = initialize(secret.to_owned()).await.unwrap();
        let user_id = auth.users().register("alice", "alice@example.test", "P@ssw0rd!23").await.unwrap();
        let result = auth.authenticate("password", Credential::password("alice", "P@ssw0rd!23")).await.unwrap();
        let AuthResult::Success(token) = result else {
            panic!("valid credentials should authenticate");
        };
        assert_eq!(token.user_id, user_id);
        assert!(auth.tokens().validate(&token).await.unwrap());
        let verifier = TokenManager::new_hmac(secret.as_bytes(), "auth-framework", "auth-framework");
        assert!(verifier.validate_jwt_token(&token.access_token).is_ok());
        let wrong_key = TokenManager::new_hmac(b"another-secret-that-is-not-the-auth-key", "auth-framework", "auth-framework");
        assert!(wrong_key.validate_jwt_token(&token.access_token).is_err());
        assert!(matches!(
            auth.authenticate("password", Credential::password("alice", "incorrect")).await.unwrap(),
            AuthResult::Failure(_)
        ));
    }
}
