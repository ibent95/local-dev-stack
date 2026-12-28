//! Bootstrap - the Laravel `bootstrap/app.php` counterpart.
//!
//! These are the factories the composition root (`src/commands/serve.rs`)
//! calls: [`routes`] builds the route table (controllers plus `/static`),
//! [`server`] binds the validated address and serves it, and [`search`] builds
//! the optional Meilisearch client.

pub mod routes;
pub mod search;
pub mod server;
