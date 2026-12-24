//! Library crate behind the `server` binary.
//!
//! Layering: controllers (HTTP) -> config (env vars read and validated) ->
//! bootstrap (factories and the route table). `src/commands` is the
//! composition root, `static/` holds the files served from `/static`.

#[path = "../bootstrap/mod.rs"]
pub mod bootstrap;
pub mod commands;
#[path = "../config/mod.rs"]
pub mod config;
pub mod controllers;
pub mod middlewares;
pub mod shared;
