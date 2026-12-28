//! Bootstrap - the Laravel `bootstrap/app.php` counterpart.
//!
//! These are the factories the composition root (`src/commands/serve.rs`)
//! calls to turn validated settings into live services: database, cache,
//! storage, Redis, LDAP, Keycloak, auth, optional search - plus the generated
//! route table.
//! Each module reads the matching `config` module and returns a
//! ready-to-use handle, so `serve.rs` stays a short list of calls.

pub mod auth;
pub mod cache;
pub mod database;
pub mod keycloak;
pub mod ldap;
pub mod redis;
pub mod routes;
pub mod search;
pub mod storage;
