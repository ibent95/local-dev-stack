use std::{fmt, io, time::{Duration, SystemTime, UNIX_EPOCH}};

use actix_web::cookie_0_18::{time, Cookie, SameSite};
use openidconnect::{
    core::{CoreAuthenticationFlow, CoreClient, CoreJwsSigningAlgorithm, CoreProviderMetadata},
    AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointMaybeSet, EndpointNotSet,
    EndpointSet, HttpRequest, HttpResponse, IssuerUrl, Nonce, OAuth2TokenResponse,
    PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse,
};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use url::Url;

use super::cache::{Cache, CacheError};

const FLOW_COOKIE: &str = "lds_keycloak_flow";
const SESSION_COOKIE: &str = "lds_keycloak_session";
const FLOW_TTL: Duration = Duration::from_secs(300);
const MAX_PROVIDER_RESPONSE: usize = 1024 * 1024;

type OidcClient = CoreClient<
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;

pub(crate) struct KeycloakConfig {
    pub issuer: Url,
    pub internal_issuer: Url,
    pub client_id: String,
    pub client_secret: Option<String>,
    pub redirect_uri: Url,
    pub post_logout_redirect_uri: Url,
    pub session_ttl: Duration,
    pub timeout: Duration,
}

#[derive(Debug)]
pub enum KeycloakError {
    InvalidFlow,
    Rejected,
    Unavailable,
    Cache(CacheError),
    InvalidSession,
}

impl fmt::Display for KeycloakError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFlow => f.write_str("invalid or expired Keycloak login transaction"),
            Self::Rejected => f.write_str("Keycloak authentication was rejected"),
            Self::Unavailable => f.write_str("Keycloak is unavailable or its OIDC configuration is invalid"),
            Self::Cache(err) => write!(f, "Keycloak session cache: {err}"),
            Self::InvalidSession => f.write_str("invalid Keycloak session data"),
        }
    }
}

impl std::error::Error for KeycloakError {}

impl From<CacheError> for KeycloakError {
    fn from(err: CacheError) -> Self {
        Self::Cache(err)
    }
}

#[derive(Serialize, Deserialize)]
struct LoginFlow {
    state: String,
    nonce: String,
    verifier: String,
}

#[derive(Serialize, Deserialize)]
pub struct UserSession {
    pub subject: String,
    pub name: String,
    pub logout_token: String,
    /// Realm roles read from the access token, when the provider includes them.
    #[serde(default)]
    pub roles: Vec<String>,
}

impl UserSession {
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|value| value == role)
    }
}

pub struct LoginRedirect {
    pub url: Url,
    pub cookie: Cookie<'static>,
}

pub struct KeycloakService {
    config: KeycloakConfig,
    http: IssuerHttp,
}

impl KeycloakService {
    pub(crate) async fn new(config: KeycloakConfig) -> Result<Self, KeycloakError> {
        super::tls::init().map_err(|_| KeycloakError::Unavailable)?;
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(config.timeout)
            .build()
            .map_err(|_| KeycloakError::Unavailable)?;
        let http = IssuerHttp {
            client,
            issuer: config.issuer.clone(),
            internal_issuer: config.internal_issuer.clone(),
        };
        let service = Self { config, http };
        service.client().await?;
        Ok(service)
    }

    async fn client(&self) -> Result<OidcClient, KeycloakError> {
        let issuer = IssuerUrl::new(self.config.issuer.as_str().to_owned())
            .map_err(|_| KeycloakError::Unavailable)?;
        let http = |request| self.http.send(request);
        let metadata = CoreProviderMetadata::discover_async(issuer, &http)
            .await
            .map_err(|err| {
                log::error!("Keycloak discovery or signing-key lookup failed: {err}");
                KeycloakError::Unavailable
            })?;
        if metadata.authorization_endpoint().as_str() != self.endpoint("/protocol/openid-connect/auth")
            || metadata.token_endpoint().map(|value| value.as_str())
                != Some(self.endpoint("/protocol/openid-connect/token").as_str())
            || metadata.jwks_uri().as_str() != self.endpoint("/protocol/openid-connect/certs")
            || !metadata.id_token_signing_alg_values_supported()
                .contains(&CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256)
        {
            log::error!("Keycloak discovery returned unexpected endpoints or does not support RS256");
            return Err(KeycloakError::Unavailable);
        }
        let redirect = RedirectUrl::new(self.config.redirect_uri.as_str().to_owned())
            .map_err(|_| KeycloakError::Unavailable)?;
        Ok(CoreClient::from_provider_metadata(
            metadata,
            ClientId::new(self.config.client_id.clone()),
            self.config.client_secret.clone().map(ClientSecret::new),
        ).set_redirect_uri(redirect))
    }

    fn endpoint(&self, suffix: &str) -> String {
        format!("{}{suffix}", self.config.issuer.as_str())
    }

    fn key(&self, kind: &str, id: &str) -> String {
        format!("keycloak:{}:{}:{kind}:{id}", self.config.issuer, self.config.client_id)
    }

    pub async fn begin(&self, cache: &Cache) -> Result<LoginRedirect, KeycloakError> {
        let client = self.client().await?;
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let (url, state, nonce) = client
            .authorize_url(CoreAuthenticationFlow::AuthorizationCode, CsrfToken::new_random, Nonce::new_random)
            .add_scope(Scope::new("profile".to_owned()))
            .add_scope(Scope::new("roles".to_owned()))
            .set_pkce_challenge(challenge)
            .url();
        let flow_id = random_token();
        let flow = LoginFlow {
            state: state.secret().to_owned(),
            nonce: nonce.secret().to_owned(),
            verifier: verifier.secret().to_owned(),
        };
        let data = serde_json::to_vec(&flow).map_err(|_| KeycloakError::InvalidSession)?;
        cache.set(&self.key("flow", &flow_id), &data, Some(FLOW_TTL)).await?;
        Ok(LoginRedirect {
            url,
            cookie: self.cookie(FLOW_COOKIE, flow_id, "/auth/callback", FLOW_TTL),
        })
    }

    pub async fn complete(
        &self,
        cache: &Cache,
        flow_id: Option<&str>,
        state: &str,
        code: &str,
        previous_session: Option<&str>,
    ) -> Result<Cookie<'static>, KeycloakError> {
        let flow_id = flow_id.filter(|value| valid_id(value)).ok_or(KeycloakError::InvalidFlow)?;
        if state.is_empty() || state.len() > 512 || code.is_empty() || code.len() > 4096 {
            return Err(KeycloakError::InvalidFlow);
        }
        let key = self.key("flow", flow_id);
        let data = cache.get(&key).await?.ok_or(KeycloakError::InvalidFlow)?;
        let flow: LoginFlow = serde_json::from_slice(&data).map_err(|_| KeycloakError::InvalidSession)?;
        if !secret_eq(&flow.state, state) {
            return Err(KeycloakError::InvalidFlow);
        }
        if !cache.delete_if_value(&key, &data).await? {
            return Err(KeycloakError::InvalidFlow);
        }

        // Rediscover the keys for every callback so signing-key rotation is honored.
        let client = self.client().await?;
        let http = |request| self.http.send(request);
        let token = client.exchange_code(AuthorizationCode::new(code.to_owned()))
            .map_err(|_| KeycloakError::Unavailable)?
            .set_pkce_verifier(PkceCodeVerifier::new(flow.verifier))
            .request_async(&http)
            .await
            .map_err(|err| match err {
                openidconnect::RequestTokenError::ServerResponse(_) => KeycloakError::Rejected,
                _ => KeycloakError::Unavailable,
            })?;
        let id_token = token.id_token().ok_or(KeycloakError::Rejected)?;
        let verifier = client.id_token_verifier()
            .set_allowed_algs([CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256]);
        let claims = id_token.claims(&verifier, &Nonce::new(flow.nonce))
            .map_err(|_| KeycloakError::Rejected)?;
        if claims.authorized_party().is_some_and(|party| party.as_str() != self.config.client_id.as_str()) {
            return Err(KeycloakError::Rejected);
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH)
            .map_err(|_| KeycloakError::InvalidSession)?.as_secs();
        if claims.issue_time().timestamp() > i64::try_from(now).unwrap_or(i64::MAX).saturating_add(60) {
            return Err(KeycloakError::Rejected);
        }
        let subject = claims.subject().as_str();
        let name = claims.preferred_username().map(|value| value.as_str()).unwrap_or(subject);
        if subject.is_empty() || subject.len() > 256 || name.is_empty() || name.len() > 256 {
            return Err(KeycloakError::Rejected);
        }
        let roles = realm_roles(token.access_token().secret());
        let session = UserSession {
            subject: subject.to_owned(),
            name: name.to_owned(),
            logout_token: random_token(),
            roles,
        };
        if let Some(previous) = previous_session.filter(|value| valid_id(value)) {
            cache.delete(&self.key("session", previous)).await?;
        }
        let session_id = random_token();
        let data = serde_json::to_vec(&session).map_err(|_| KeycloakError::InvalidSession)?;
        cache.set(&self.key("session", &session_id), &data, Some(self.config.session_ttl)).await?;
        Ok(self.cookie(SESSION_COOKIE, session_id, "/", self.config.session_ttl))
    }

    pub async fn session(&self, cache: &Cache, id: Option<&str>) -> Result<Option<UserSession>, KeycloakError> {
        let Some(id) = id.filter(|value| valid_id(value)) else {
            return Ok(None);
        };
        let Some(data) = cache.get(&self.key("session", id)).await? else {
            return Ok(None);
        };
        let session = serde_json::from_slice(&data).map_err(|_| KeycloakError::InvalidSession)?;
        Ok(Some(session))
    }

    pub async fn logout(&self, cache: &Cache, id: &str, token: &str) -> Result<Option<Url>, KeycloakError> {
        let Some(session) = self.session(cache, Some(id)).await? else {
            return Ok(None);
        };
        if !secret_eq(&session.logout_token, token) {
            return Ok(None);
        }
        cache.delete(&self.key("session", id)).await?;
        let mut url = Url::parse(&self.endpoint("/protocol/openid-connect/logout"))
            .map_err(|_| KeycloakError::Unavailable)?;
        url.query_pairs_mut()
            .append_pair("client_id", &self.config.client_id)
            .append_pair("post_logout_redirect_uri", self.config.post_logout_redirect_uri.as_str());
        Ok(Some(url))
    }

    pub fn flow_cookie_name() -> &'static str {
        FLOW_COOKIE
    }

    pub fn session_cookie_name() -> &'static str {
        SESSION_COOKIE
    }

    pub fn matches_issuer(&self, issuer: &str) -> bool {
        self.config.issuer.as_str() == issuer
    }

    pub fn clear_flow_cookie(&self) -> Cookie<'static> {
        self.cookie(FLOW_COOKIE, String::new(), "/auth/callback", Duration::ZERO)
    }

    pub fn clear_session_cookie(&self) -> Cookie<'static> {
        self.cookie(SESSION_COOKIE, String::new(), "/", Duration::ZERO)
    }

    fn cookie(&self, name: &'static str, value: String, path: &'static str, ttl: Duration) -> Cookie<'static> {
        Cookie::build((name, value))
            .path(path)
            .http_only(true)
            .secure(self.config.redirect_uri.scheme() == "https")
            .same_site(SameSite::Lax)
            .max_age(time::Duration::seconds(ttl.as_secs() as i64))
            .finish()
    }
}

fn random_token() -> String {
    CsrfToken::new_random().secret().to_owned()
}

/// Read `realm_access.roles` from the access token returned by the token
/// endpoint. The token comes from the authenticated backchannel, so the
/// payload is trusted without a second signature check.
fn realm_roles(access_token: &str) -> Vec<String> {
    use base64::Engine as _;
    let Some(payload) = access_token.split('.').nth(1) else {
        return Vec::new();
    };
    let Ok(bytes) = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload) else {
        return Vec::new();
    };
    let Ok(claims) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Vec::new();
    };
    let Some(roles) = claims.pointer("/realm_access/roles").and_then(|value| value.as_array())
    else {
        return Vec::new();
    };
    let mut result: Vec<String> = Vec::new();
    for role in roles {
        let Some(role) = role.as_str() else {
            continue;
        };
        if role.is_empty() || role.len() > 64 || result.len() >= 50 {
            continue;
        }
        if !result.iter().any(|existing| existing == role) {
            result.push(role.to_owned());
        }
    }
    result
}

fn valid_id(id: &str) -> bool {
    (22..=128).contains(&id.len())
        && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn secret_eq(first: &str, second: &str) -> bool {
    first.as_bytes().ct_eq(second.as_bytes()).into()
}

struct IssuerHttp {
    client: reqwest::Client,
    issuer: Url,
    internal_issuer: Url,
}

impl IssuerHttp {
    async fn send(&self, request: HttpRequest) -> io::Result<HttpResponse> {
        let (parts, body) = request.into_parts();
        let public = parts.uri.to_string();
        let suffix = public.strip_prefix(self.issuer.as_str())
            .ok_or_else(|| io::Error::other("OIDC endpoint is outside the configured issuer"))?;
        if !matches!(
            (parts.method.as_str(), suffix),
            ("GET", "/.well-known/openid-configuration")
                | ("GET", "/protocol/openid-connect/certs")
                | ("POST", "/protocol/openid-connect/token")
        ) {
            return Err(io::Error::other("unexpected Keycloak OIDC endpoint"));
        }
        let target = Url::parse(&format!("{}{suffix}", self.internal_issuer))
            .map_err(|_| io::Error::other("invalid internal Keycloak endpoint"))?;
        let mut request = reqwest::Request::new(parts.method, target);
        *request.headers_mut() = parts.headers;
        request.headers_mut().remove(reqwest::header::HOST);
        *request.body_mut() = Some(body.into());
        let mut response = self.client.execute(request).await.map_err(backchannel_error)?;
        if response.content_length().is_some_and(|length| length > MAX_PROVIDER_RESPONSE as u64) {
            return Err(io::Error::other("Keycloak response exceeds the size limit"));
        }
        let mut builder = openidconnect::http::Response::builder()
            .status(response.status())
            .version(response.version());
        for (name, value) in response.headers() {
            builder = builder.header(name, value);
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(backchannel_error)?
        {
            if body.len().saturating_add(chunk.len()) > MAX_PROVIDER_RESPONSE {
                return Err(io::Error::other("Keycloak response exceeds the size limit"));
            }
            body.extend_from_slice(&chunk);
        }
        builder.body(body).map_err(|_| io::Error::other("invalid Keycloak response"))
    }
}

fn backchannel_error(err: reqwest::Error) -> io::Error {
    let reason = if err.is_timeout() {
        "timed out"
    } else if err.is_connect() {
        "could not connect"
    } else {
        "failed"
    };
    log::warn!("Keycloak backchannel request {reason}");
    io::Error::other(format!("Keycloak backchannel request {reason}"))
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, net::TcpListener, sync::{Arc, Mutex}};

    use actix_web::{http::{header, StatusCode}, test, web, App, HttpServer};
    use openidconnect::{
        core::{CoreIdToken, CoreIdTokenClaims, CoreJsonWebKeySet, CoreRsaPrivateSigningKey},
        Audience, EndUserUsername, JsonWebKeyId, PrivateSigningKey, StandardClaims,
        SubjectIdentifier,
    };
    use rsa::{pkcs1::EncodeRsaPrivateKey, pkcs8::LineEnding, RsaPrivateKey};
    use sea_orm::Database;

    use super::*;
    use crate::{controllers::{auth_controller, home_controller}, shared::database::AppDatabase, state::AppState};

    #[derive(Clone, Copy, Default)]
    enum Fault {
        #[default]
        None,
        Nonce,
        Issuer,
        Audience,
        Signature,
        Expired,
        AuthorizedParty,
    }

    #[derive(Default)]
    struct Expected {
        nonce: String,
        challenge: String,
        fault: Fault,
        confidential: bool,
    }

    struct MockProvider {
        issuer: String,
        signing_key: CoreRsaPrivateSigningKey,
        keys: CoreJsonWebKeySet,
        expected: Mutex<Expected>,
    }

    async fn discovery(mock: web::Data<Arc<MockProvider>>) -> actix_web::HttpResponse {
        actix_web::HttpResponse::Ok().json(serde_json::json!({
            "issuer": mock.issuer,
            "authorization_endpoint": format!("{}/protocol/openid-connect/auth", mock.issuer),
            "token_endpoint": format!("{}/protocol/openid-connect/token", mock.issuer),
            "jwks_uri": format!("{}/protocol/openid-connect/certs", mock.issuer),
            "response_types_supported": ["code"],
            "subject_types_supported": ["public"],
            "id_token_signing_alg_values_supported": ["RS256"]
        }))
    }

    async fn jwks(mock: web::Data<Arc<MockProvider>>) -> actix_web::HttpResponse {
        actix_web::HttpResponse::Ok().json(&mock.keys)
    }

    async fn exchange(
        request: actix_web::HttpRequest,
        mock: web::Data<Arc<MockProvider>>,
        form: web::Form<HashMap<String, String>>,
    ) -> actix_web::HttpResponse {
        let expected = mock.expected.lock().unwrap();
        let verifier = form.get("code_verifier").cloned().unwrap_or_default();
        let client_matches = if expected.confidential {
            !form.contains_key("client_id")
                && request.headers().get(header::AUTHORIZATION).and_then(|value| value.to_str().ok())
                    == Some("Basic dGVzdC13ZWI6dGVzdC1zZWNyZXQ=")
        } else {
            form.get("client_id").map(String::as_str) == Some("test-web")
        };
        if !(43..=128).contains(&verifier.len())
            || PkceCodeChallenge::from_code_verifier_sha256(&PkceCodeVerifier::new(verifier)).as_str()
                != expected.challenge
            || !client_matches
            || form.get("code").map(String::as_str) != Some("test-code")
            || form.get("grant_type").map(String::as_str) != Some("authorization_code")
            || form.get("redirect_uri").map(String::as_str) != Some("http://app.test/auth/callback")
        {
            return actix_web::HttpResponse::BadRequest().json(serde_json::json!({"error": "invalid_grant"}));
        }
        let issuer = match expected.fault {
            Fault::Issuer => "http://other.test/realms/other",
            _ => &mock.issuer,
        };
        let audience = match expected.fault {
            Fault::Audience => "another-client",
            _ => "test-web",
        };
        let nonce = match expected.fault {
            Fault::Nonce => "incorrect-nonce",
            _ => &expected.nonce,
        };
        let now = SystemTime::now();
        let expiry = match expected.fault {
            Fault::Expired => now - Duration::from_secs(60),
            _ => now + Duration::from_secs(300),
        };
        let claims = CoreIdTokenClaims::new(
            IssuerUrl::new(issuer.to_owned()).unwrap(),
            vec![Audience::new(audience.to_owned())],
            expiry.into(),
            now.into(),
            StandardClaims::new(SubjectIdentifier::new("user-123".into()))
                .set_preferred_username(Some(EndUserUsername::new("<Ada>".into()))),
            Default::default(),
        ).set_nonce(Some(Nonce::new(nonce.to_owned())))
            .set_authorized_party(match expected.fault {
                Fault::AuthorizedParty => Some(ClientId::new("another-client".into())),
                _ => Some(ClientId::new("test-web".into())),
            });
        let mut token = CoreIdToken::new(
            claims,
            &mock.signing_key,
            CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256,
            None,
            None,
        ).unwrap().to_string();
        if matches!(expected.fault, Fault::Signature) {
            let start = token.rfind('.').unwrap() + 1;
            let replacement = if &token[start..start + 1] == "A" { "B" } else { "A" };
            token.replace_range(start..start + 1, replacement);
        }
        actix_web::HttpResponse::Ok().json(serde_json::json!({
            "access_token": "synthetic-access-token",
            "token_type": "Bearer",
            "expires_in": 300,
            "id_token": token
        }))
    }

    async fn mock_provider() -> (Arc<MockProvider>, Arc<KeycloakService>, actix_web::dev::ServerHandle) {
        let mut rng = rand::thread_rng();
        let private = RsaPrivateKey::new(&mut rng, 2048).unwrap();
        let pem = private.to_pkcs1_pem(LineEnding::LF).unwrap();
        let signing_key = CoreRsaPrivateSigningKey::from_pem(
            pem.as_str(), Some(JsonWebKeyId::new("synthetic-key".into())),
        ).unwrap();
        let keys = CoreJsonWebKeySet::new(vec![signing_key.as_verification_key()]);
        let mock = Arc::new(MockProvider {
            issuer: "http://issuer.test/realms/test".into(),
            signing_key,
            keys,
            expected: Mutex::new(Expected::default()),
        });
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server_mock = mock.clone();
        let server = HttpServer::new(move || {
            App::new()
                .app_data(web::Data::new(server_mock.clone()))
                .route("/realms/test/.well-known/openid-configuration", web::get().to(discovery))
                .route("/realms/test/protocol/openid-connect/certs", web::get().to(jwks))
                .route("/realms/test/protocol/openid-connect/token", web::post().to(exchange))
        }).workers(1).listen(listener).unwrap().run();
        let handle = server.handle();
        actix_web::rt::spawn(server);
        let config = KeycloakConfig {
            issuer: Url::parse(&mock.issuer).unwrap(),
            internal_issuer: Url::parse(&format!("http://127.0.0.1:{port}/realms/test")).unwrap(),
            client_id: "test-web".into(),
            client_secret: None,
            redirect_uri: Url::parse("http://app.test/auth/callback").unwrap(),
            post_logout_redirect_uri: Url::parse("http://app.test/").unwrap(),
            session_ttl: Duration::from_secs(60),
            timeout: Duration::from_secs(5),
        };
        let service = Arc::new(KeycloakService::new(config).await.unwrap());
        (mock, service, handle)
    }

    fn expect_login(mock: &MockProvider, location: &str, fault: Fault) -> String {
        let url = Url::parse(location).unwrap();
        assert_eq!(url.as_str().split('?').next().unwrap(), format!("{}/protocol/openid-connect/auth", mock.issuer));
        let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(query.get("code_challenge_method").map(String::as_str), Some("S256"));
        assert_eq!(query.get("client_id").map(String::as_str), Some("test-web"));
        assert!(query.get("scope").unwrap().split_whitespace().any(|scope| scope == "openid"));
        assert!(query.get("scope").unwrap().split_whitespace().any(|scope| scope == "roles"));
        *mock.expected.lock().unwrap() = Expected {
            nonce: query["nonce"].clone(),
            challenge: query["code_challenge"].clone(),
            fault,
            confidential: false,
        };
        query["state"].clone()
    }

    async fn app_state(service: Arc<KeycloakService>, cache: Cache, storage_root: &std::path::Path) -> AppState {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        let storage = crate::bootstrap::storage::local(storage_root).unwrap();
        AppState {
            db: AppDatabase::Sql(db),
            cache,
            redis: None,
            storage,
            auth: None,
            keycloak: Some(service),
            ldap: None,
            search: None,
            hostname: "app.test".into(),
            environment: crate::config::app::Environment::Production,
            debug: false,
        }
    }

    #[actix_web::test]
    async fn web_login_validates_pkce_creates_session_and_logs_out() {
        let (mock, keycloak, server) = mock_provider().await;
        let directory = tempfile::tempdir().unwrap();
        let cache = Cache::file(directory.path(), "keycloak-test".into()).unwrap();
        let state = app_state(keycloak.clone(), cache.clone(), directory.path()).await;
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(state))
                .service(auth_controller::login)
                .service(auth_controller::callback)
                .service(auth_controller::profile)
                .service(auth_controller::logout)
                .service(home_controller::index),
        ).await;

        let response = test::call_service(&app, test::TestRequest::get().uri("/auth/me").to_request()).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let response = test::call_service(&app, test::TestRequest::get().uri("/auth/login").to_request()).await;
        assert_eq!(response.status(), StatusCode::FOUND);
        let location = response.headers().get(header::LOCATION).unwrap().to_str().unwrap();
        let state = expect_login(&mock, location, Fault::None);
        let flow = response.response().cookies_0_18().find(|cookie| cookie.name() == FLOW_COOKIE).unwrap().into_owned();
        assert_eq!(flow.http_only(), Some(true));
        assert_eq!(flow.same_site(), Some(SameSite::Lax));
        assert_eq!(flow.path(), Some("/auth/callback"));

        let wrong = test::TestRequest::get().uri("/auth/callback?code=test-code&state=wrong")
            .cookie_0_18(flow.clone()).to_request();
        let response = test::call_service(&app, wrong).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(response.headers().get(header::CACHE_CONTROL).unwrap(), "no-store");
        assert_eq!(response.headers().get(header::REFERRER_POLICY).unwrap(), "no-referrer");
        let malformed = test::TestRequest::get().uri("/auth/callback?state=one&state=two")
            .cookie_0_18(flow.clone()).to_request();
        let response = test::call_service(&app, malformed).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(response.headers().get(header::CACHE_CONTROL).unwrap(), "no-store");
        assert_eq!(response.headers().get(header::REFERRER_POLICY).unwrap(), "no-referrer");
        let wrong_issuer = format!("/auth/callback?code=test-code&state={state}&iss=https%3A%2F%2Fother.test");
        let response = test::call_service(
            &app, test::TestRequest::get().uri(&wrong_issuer).cookie_0_18(flow.clone()).to_request(),
        ).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let uri = format!("/auth/callback?code=test-code&state={state}");
        let response = test::call_service(&app, test::TestRequest::get().uri(&uri).cookie_0_18(flow.clone()).to_request()).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let session = response.response().cookies_0_18().find(|cookie| cookie.name() == SESSION_COOKIE).unwrap().into_owned();
        assert_eq!(session.http_only(), Some(true));
        assert_eq!(session.same_site(), Some(SameSite::Lax));
        assert_eq!(session.path(), Some("/"));
        assert_eq!(
            test::call_service(&app, test::TestRequest::get().uri(&uri).cookie_0_18(flow).to_request()).await.status(),
            StatusCode::BAD_REQUEST,
        );
        let response = test::call_service(&app, test::TestRequest::get().uri("/auth/me").cookie_0_18(session.clone()).to_request()).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = test::read_body_json(response).await;
        assert_eq!(body, serde_json::json!({"subject": "user-123", "name": "<Ada>"}));
        let response = test::call_service(&app, test::TestRequest::get().uri("/").cookie_0_18(session.clone()).to_request()).await;
        assert_eq!(response.headers().get(header::CACHE_CONTROL).unwrap(), "no-store");
        let body = test::read_body(response).await;
        assert!(std::str::from_utf8(&body).unwrap().contains("&#60;Ada&#62;"));

        let wrong = test::TestRequest::post().uri("/auth/logout").cookie_0_18(session.clone())
            .set_form([("token", "wrong")]).to_request();
        assert_eq!(test::call_service(&app, wrong).await.status(), StatusCode::FORBIDDEN);
        let stored = keycloak.session(&cache, Some(session.value())).await.unwrap().unwrap();
        let logout = test::TestRequest::post().uri("/auth/logout").cookie_0_18(session.clone())
            .set_form([("token", stored.logout_token)]).to_request();
        let response = test::call_service(&app, logout).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let logout_url = Url::parse(response.headers().get(header::LOCATION).unwrap().to_str().unwrap()).unwrap();
        assert_eq!(logout_url.path(), "/realms/test/protocol/openid-connect/logout");
        let params: HashMap<_, _> = logout_url.query_pairs().into_owned().collect();
        assert_eq!(params["client_id"], "test-web");
        assert_eq!(params["post_logout_redirect_uri"], "http://app.test/");
        let response = test::call_service(&app, test::TestRequest::get().uri("/auth/me").cookie_0_18(session).to_request()).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let confidential = KeycloakService::new(KeycloakConfig {
            issuer: keycloak.config.issuer.clone(),
            internal_issuer: keycloak.config.internal_issuer.clone(),
            client_id: "test-web".into(),
            client_secret: Some("test-secret".into()),
            redirect_uri: keycloak.config.redirect_uri.clone(),
            post_logout_redirect_uri: keycloak.config.post_logout_redirect_uri.clone(),
            session_ttl: Duration::from_secs(60),
            timeout: Duration::from_secs(5),
        }).await.unwrap();
        let login = confidential.begin(&cache).await.unwrap();
        let state = expect_login(&mock, login.url.as_str(), Fault::None);
        mock.expected.lock().unwrap().confidential = true;
        assert!(confidential.complete(&cache, Some(login.cookie.value()), &state, "test-code", None).await.is_ok());
        server.stop(false).await;
    }

    #[actix_web::test]
    async fn invalid_signed_identity_claims_cannot_create_sessions() {
        let (mock, keycloak, server) = mock_provider().await;
        let directory = tempfile::tempdir().unwrap();
        let cache = Cache::file(directory.path(), "keycloak-test".into()).unwrap();
        let state = app_state(keycloak, cache, directory.path()).await;
        let app = test::init_service(
            App::new().app_data(web::Data::new(state))
                .service(auth_controller::login).service(auth_controller::callback),
        ).await;
        for fault in [Fault::Nonce, Fault::Issuer, Fault::Audience, Fault::Signature, Fault::Expired, Fault::AuthorizedParty] {
            let response = test::call_service(&app, test::TestRequest::get().uri("/auth/login").to_request()).await;
            let location = response.headers().get(header::LOCATION).unwrap().to_str().unwrap();
            let state = expect_login(&mock, location, fault);
            let flow = response.response().cookies_0_18().find(|cookie| cookie.name() == FLOW_COOKIE).unwrap().into_owned();
            let uri = format!("/auth/callback?code=test-code&state={state}");
            let response = test::call_service(&app, test::TestRequest::get().uri(&uri).cookie_0_18(flow).to_request()).await;
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
            assert!(response.response().cookies_0_18().all(|cookie| cookie.name() != SESSION_COOKIE));
        }
        server.stop(false).await;
    }

    #[actix_web::test]
    async fn concurrent_callbacks_cannot_reuse_a_login_transaction() {
        let (mock, keycloak, server) = mock_provider().await;
        let directory = tempfile::tempdir().unwrap();
        let cache = Cache::file(directory.path(), "keycloak-test".into()).unwrap();
        let login = keycloak.begin(&cache).await.unwrap();
        let state = expect_login(&mock, login.url.as_str(), Fault::None);
        let flow_id = login.cookie.value();
        let first = keycloak.complete(&cache, Some(flow_id), &state, "test-code", None);
        let second = keycloak.complete(&cache, Some(flow_id), &state, "test-code", None);
        let (first, second) = tokio::join!(first, second);
        assert_eq!(usize::from(first.is_ok()) + usize::from(second.is_ok()), 1);
        assert!(matches!(first, Err(KeycloakError::InvalidFlow))
            || matches!(second, Err(KeycloakError::InvalidFlow)));
        server.stop(false).await;
    }

    #[actix_web::test]
    async fn backchannel_rejects_untrusted_endpoints_and_secure_cookies_are_marked() {
        let (_, service, server) = mock_provider().await;
        let request = openidconnect::http::Request::builder()
            .uri("http://attacker.test/realms/test/protocol/openid-connect/certs")
            .body(Vec::new()).unwrap();
        assert!(service.http.send(request).await.is_err());
        let config = KeycloakConfig {
            issuer: service.config.issuer.clone(),
            internal_issuer: service.config.internal_issuer.clone(),
            client_id: "test-web".into(),
            client_secret: None,
            redirect_uri: Url::parse("https://app.test/auth/callback").unwrap(),
            post_logout_redirect_uri: Url::parse("https://app.test/").unwrap(),
            session_ttl: Duration::from_secs(60),
            timeout: Duration::from_secs(5),
        };
        let secure = KeycloakService::new(config).await.unwrap();
        assert_eq!(secure.cookie(SESSION_COOKIE, random_token(), "/", Duration::from_secs(60)).secure(), Some(true));
        server.stop(false).await;
    }

    #[actix_web::test]
    #[ignore = "requires a reachable Keycloak realm; only discovery and public keys are read"]
    async fn live_keycloak_discovery() {
        let issuer = std::env::var("LDS_TEST_KEYCLOAK_ISSUER").expect("set LDS_TEST_KEYCLOAK_ISSUER");
        let internal = std::env::var("LDS_TEST_KEYCLOAK_INTERNAL_ISSUER")
            .expect("set LDS_TEST_KEYCLOAK_INTERNAL_ISSUER");
        let service = KeycloakService::new(KeycloakConfig {
            issuer: Url::parse(&issuer).unwrap(),
            internal_issuer: Url::parse(&internal).unwrap(),
            client_id: "lds-web".into(),
            client_secret: None,
            redirect_uri: Url::parse("http://app.test/auth/callback").unwrap(),
            post_logout_redirect_uri: Url::parse("http://app.test/").unwrap(),
            session_ttl: Duration::from_secs(60),
            timeout: Duration::from_secs(10),
        }).await.unwrap();
        let directory = tempfile::tempdir().unwrap();
        let cache = Cache::file(directory.path(), "live-discovery-test".into()).unwrap();
        let login = service.begin(&cache).await.unwrap();
        assert_eq!(login.url.as_str().split('?').next().unwrap(), service.endpoint("/protocol/openid-connect/auth"));
        let query: HashMap<_, _> = login.url.query_pairs().into_owned().collect();
        assert_eq!(query.get("client_id").map(String::as_str), Some("lds-web"));
        assert_eq!(query.get("code_challenge_method").map(String::as_str), Some("S256"));
    }

    #[actix_web::test]
    async fn realm_roles_keep_unique_valid_roles_and_ignore_malformed_tokens() {
        use base64::Engine as _;
        let payload = serde_json::json!({
            "realm_access": { "roles": ["admin", "developer", "admin", "", 42] }
        });
        let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(payload.to_string());
        assert_eq!(
            realm_roles(&format!("header.{encoded}.signature")),
            vec!["admin", "developer"]
        );
        assert!(realm_roles("not-a-jwt").is_empty());
        assert!(realm_roles("header.!notbase64!.signature").is_empty());
        assert!(realm_roles("header.e30.signature").is_empty());
    }
}
