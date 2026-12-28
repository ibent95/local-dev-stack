//! HTTP handlers. Add a module per resource and register its route in
//! `bootstrap/routes.rs`.

pub mod health;
pub mod metrics;
pub mod root;
