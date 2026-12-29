use actix_web::{get, http::header, post, web, HttpRequest, HttpResponse, ResponseError};

use crate::error::AppError;
use crate::requests::auth_request::{KeycloakCallback, LogoutRequest};
use crate::responses::auth_response::AuthResponse;
use crate::shared::keycloak::{KeycloakError, KeycloakService};
use crate::state::AppState;

#[get("/auth/login")]
pub async fn login(state: web::Data<AppState>) -> Result<HttpResponse, AppError> {
    let keycloak = state.keycloak.as_ref().ok_or_else(|| AppError::NotFound("auth is disabled".into()))?;
    let login = keycloak.begin(&state.cache).await?;
    Ok(HttpResponse::Found()
        .insert_header((header::LOCATION, login.url.as_str()))
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .insert_header((header::REFERRER_POLICY, "no-referrer"))
        .cookie_0_18(login.cookie)
        .finish())
}

#[get("/auth/callback")]
pub async fn callback(
    request: HttpRequest,
    state: web::Data<AppState>,
) -> HttpResponse {
    let mut response = match finish_login(&request, &state).await {
        Ok(response) => response,
        Err(error) => error.error_response(),
    };
    response.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
    response.headers_mut().insert(header::REFERRER_POLICY, header::HeaderValue::from_static("no-referrer"));
    response
}

async fn finish_login(request: &HttpRequest, state: &AppState) -> Result<HttpResponse, AppError> {
    let keycloak = state.keycloak.as_ref().ok_or_else(|| AppError::NotFound("auth is disabled".into()))?;
    let query = web::Query::<KeycloakCallback>::from_query(request.query_string())
        .map_err(|_| KeycloakError::InvalidFlow)?;
    if query.error.is_some() {
        return Err(KeycloakError::Rejected.into());
    }
    if query.iss.as_deref().is_some_and(|issuer| !keycloak.matches_issuer(issuer)) {
        return Err(KeycloakError::InvalidFlow.into());
    }
    let code = query.code.as_deref().ok_or(KeycloakError::InvalidFlow)?;
    let csrf = query.state.as_deref().ok_or(KeycloakError::InvalidFlow)?;
    let flow = request.cookie_0_18(KeycloakService::flow_cookie_name());
    let previous = request.cookie_0_18(KeycloakService::session_cookie_name());
    let session = keycloak.complete(
        &state.cache,
        flow.as_ref().map(|cookie| cookie.value()),
        csrf,
        code,
        previous.as_ref().map(|cookie| cookie.value()),
    ).await?;
    Ok(HttpResponse::SeeOther()
        .insert_header((header::LOCATION, "/"))
        .cookie_0_18(session)
        .cookie_0_18(keycloak.clear_flow_cookie())
        .finish())
}

#[get("/auth/me")]
pub async fn profile(request: HttpRequest, state: web::Data<AppState>) -> Result<HttpResponse, AppError> {
    let keycloak = state.keycloak.as_ref().ok_or_else(|| AppError::NotFound("auth is disabled".into()))?;
    let cookie = request.cookie_0_18(KeycloakService::session_cookie_name());
    let session = keycloak.session(&state.cache, cookie.as_ref().map(|value| value.value())).await?;
    match session {
        Some(session) => Ok(HttpResponse::Ok()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .json(AuthResponse::from(&session))),
        None => Ok(HttpResponse::Unauthorized()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .finish()),
    }
}

#[post("/auth/logout")]
pub async fn logout(
    request: HttpRequest,
    state: web::Data<AppState>,
    form: web::Form<LogoutRequest>,
) -> Result<HttpResponse, AppError> {
    let keycloak = state.keycloak.as_ref().ok_or_else(|| AppError::NotFound("auth is disabled".into()))?;
    let Some(cookie) = request.cookie_0_18(KeycloakService::session_cookie_name()) else {
        return Ok(HttpResponse::Unauthorized().insert_header((header::CACHE_CONTROL, "no-store")).finish());
    };
    let Some(url) = keycloak.logout(&state.cache, cookie.value(), &form.token).await? else {
        return Ok(HttpResponse::Forbidden().insert_header((header::CACHE_CONTROL, "no-store")).finish());
    };
    Ok(HttpResponse::SeeOther()
        .insert_header((header::LOCATION, url.as_str()))
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .insert_header((header::REFERRER_POLICY, "no-referrer"))
        .cookie_0_18(keycloak.clear_session_cookie())
        .finish())
}
