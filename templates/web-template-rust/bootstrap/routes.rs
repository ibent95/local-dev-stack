// Route registration used by `App::configure`. `framework/build.rs` regenerates
// everything below the AUTO-GENERATED marker from the actix attributes in
// `src/controllers` - add controller functions, not routes, and they appear
// here on the next build.
use actix_files::Files;
use actix_web::web::ServiceConfig;
use crate::controllers::auth_controller::login as auth_controller_login;
use crate::controllers::auth_controller::callback as auth_controller_callback;
use crate::controllers::auth_controller::profile as auth_controller_profile;
use crate::controllers::auth_controller::logout as auth_controller_logout;
use crate::controllers::health_controller::health as health_controller_health;
use crate::controllers::home_controller::index as home_controller_index;
use crate::controllers::home_controller::greet as home_controller_greet;
use crate::controllers::metrics_controller::metrics as metrics_controller_metrics;

/// Framework-level routes: static assets. Health and page routes live in
/// `src/controllers` and are registered below.
pub fn web_config(cfg: &mut ServiceConfig) {
    cfg.service(Files::new("/static", "./static"));
}

/// Controller routes (auto-generated registrations).
pub fn api_config(cfg: &mut ServiceConfig) {
    // AUTO-GENERATED ROUTES BELOW
    cfg.service(auth_controller_login);
    cfg.service(auth_controller_callback);
    cfg.service(auth_controller_profile);
    cfg.service(auth_controller_logout);
    cfg.service(health_controller_health);
    cfg.service(home_controller_index);
    cfg.service(home_controller_greet);
    cfg.service(metrics_controller_metrics);
}
