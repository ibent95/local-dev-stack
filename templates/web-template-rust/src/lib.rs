//! Library crate behind the `server` binary.
//!
//! Layering: controllers (HTTP) -> services (business rules) -> repositories
//! (database access) -> models (SQL entities / MongoDB documents). `config/`
//! is the declarative env -> value settings, `bootstrap/` the factories that
//! turn them into live services plus the generated routes; `framework/` holds
//! the binary, codegen build script and `make` stubs.

#[path = "../bootstrap/mod.rs"]
pub mod bootstrap;
pub mod commands;
#[path = "../config/mod.rs"]
pub mod config;
pub mod controllers;
pub mod enums;
pub mod error;
pub mod middlewares;
pub mod models;
pub mod repositories;
pub mod requests;
pub mod responses;
pub mod services;
pub mod shared;
pub mod state;
