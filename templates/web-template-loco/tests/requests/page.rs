use web_template_loco::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

/// The server-side rendered root page.
///
/// This asserts the whole path end to end — route, `ViewEngine` extractor,
/// Tera lookup, i18n function — rather than just a 200. `tests/views` renders
/// the same template directly, but nothing connected it to a route, which is
/// exactly how the starter came to ship a template that no request could
/// reach.
#[tokio::test]
#[serial]
async fn can_get_home_page() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/").await;

        assert_eq!(res.status_code(), 200);
        assert!(
            res.text().contains("Hello World"),
            "expected the rendered view, got: {}",
            res.text()
        );
    })
    .await;
}

/// The form on the home page posts back to the same app and renders the name.
#[tokio::test]
#[serial]
async fn can_submit_greet() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.post("/greet").form(&[("name", "Ada")]).await;

        assert_eq!(res.status_code(), 200);
        assert!(
            res.text().contains("Hello, Ada!"),
            "expected the rendered greeting, got: {}",
            res.text()
        );
    })
    .await;
}