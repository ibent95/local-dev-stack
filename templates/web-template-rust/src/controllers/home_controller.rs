use actix_web::{get, post, web, HttpRequest, HttpResponse};
use askama::Template;

use crate::error::AppError;
use crate::requests::greet_request::{GreetQuery, GreetRequest};
use crate::responses::greet_response::GreetResponse;
use crate::state::AppState;

/// The baseline page: one controller, one template, no persistence.
#[get("/")]
pub async fn index(
    request: HttpRequest,
    state: web::Data<AppState>,
    query: web::Query<GreetQuery>,
) -> Result<HttpResponse, AppError> {
    let session = crate::shared::session::optional_session(&request, &state).await?;
    let page = GreetResponse::new(&state.hostname, query.validated_name()?)
        .with_keycloak(state.keycloak.is_some(), session.as_ref());
    let mut response = HttpResponse::Ok();
    if state.keycloak.is_some() {
        response.insert_header(("Cache-Control", "no-store"));
    }
    Ok(response
        .content_type("text/html; charset=utf-8")
        .body(page.render()?))
}

/// Minimal form handler: validate the input, then redirect back to `GET /`
/// with the name in the query string (Post/Redirect/Get). Swap this for a
/// service call when there is real work to do.
#[post("/greet")]
pub async fn greet(form: web::Form<GreetRequest>) -> Result<HttpResponse, AppError> {
    let name = form.validated_name()?;
    let query = serde_urlencoded::to_string([("name", name)])
        .map_err(|err| AppError::BadRequest(format!("invalid name: {err}")))?;
    Ok(HttpResponse::SeeOther()
        .insert_header(("Location", format!("/?{query}")))
        .finish())
}

#[cfg(test)]
mod tests {
    use actix_web::{
        http::{header, StatusCode},
        test, web, App,
    };
    use sea_orm::Database;

    use super::{greet, index};
    use crate::shared::{cache::Cache, database::AppDatabase};
    use crate::state::AppState;

    #[actix_web::test]
    async fn form_redirects_to_an_escaped_page_and_rejects_unknown_fields() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        let storage_dir = tempfile::tempdir().unwrap();
        let storage = crate::bootstrap::storage::local(storage_dir.path()).unwrap();
        let cache_dir = tempfile::tempdir().unwrap();
        let cache = Cache::file(cache_dir.path(), "test".into()).unwrap();
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(AppState {
                    db: AppDatabase::Sql(db),
                    cache,
                    redis: None,
                    storage,
                    auth: None,
                    keycloak: None,
                    ldap: None,
                    search: None,
                    hostname: "test-host".to_owned(),
                    environment: crate::config::app::Environment::Production,
                    debug: false,
                }))
                .service(index)
                .service(greet),
        )
        .await;

        let request = test::TestRequest::post()
            .uri("/greet")
            .set_form([("name", "  Ada & <developer>  ")])
            .to_request();
        let response = test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let location = response
            .headers()
            .get(header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(location, "/?name=Ada+%26+%3Cdeveloper%3E");

        let request = test::TestRequest::get().uri(location).to_request();
        let body = test::call_and_read_body(&app, request).await;
        assert!(
            std::str::from_utf8(&body)
                .unwrap()
                .contains("Ada &#38; &#60;developer&#62;")
        );

        let request = test::TestRequest::post()
            .uri("/greet")
            .set_form([("name", "Ada"), ("role", "admin")])
            .to_request();
        assert_eq!(
            test::call_service(&app, request).await.status(),
            StatusCode::BAD_REQUEST
        );
    }
}
