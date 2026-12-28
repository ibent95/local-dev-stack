use serde::Serialize;
use serde_json::Value;

use super::common::{Common, CommonError};
use super::http::{Http, HttpError};
use super::response::Response;

/// Single entry point to the shared services - the Rust counterpart of the
/// Laravel service boilerplate's `utility()` helper.
#[derive(Clone, Copy, Default)]
pub struct Utility;

impl Utility {
    /// Return a random version 4 UUID.
    pub fn uuid(&self) -> String {
        Common.uuid()
    }

    /// Return `length` random hexadecimal characters.
    pub fn random_code(&self, length: usize) -> Result<String, CommonError> {
        Common.random_code(length)
    }

    /// Build a 200 response envelope.
    pub fn ok<T: Serialize>(&self, data: T, message: &str) -> Value {
        Response.ok(data, message)
    }

    /// Build a 201 response envelope.
    pub fn created<T: Serialize>(&self, data: T, message: &str) -> Value {
        Response.created(data, message)
    }

    /// Build an error response envelope.
    pub fn error(&self, message: &str, status: u16) -> Value {
        Response.error(message, status)
    }

    /// Write an informational log line.
    pub fn info(&self, message: &str) {
        log::info!("{message}");
    }

    /// Write a warning log line.
    pub fn warn(&self, message: &str) {
        log::warn!("{message}");
    }

    /// Write an error log line.
    pub fn error_log(&self, message: &str) {
        log::error!("{message}");
    }

    /// Write a debug log line.
    pub fn debug(&self, message: &str) {
        log::debug!("{message}");
    }

    /// Send a GET request through the shared HTTP client.
    pub async fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<String, HttpError> {
        Http.get(url, headers).await
    }

    /// Send a JSON body through the shared HTTP client.
    pub async fn post_json(
        &self,
        url: &str,
        body: &Value,
        headers: &[(&str, &str)],
    ) -> Result<String, HttpError> {
        Http.post_json(url, body, headers).await
    }
}

/// Return the shared services.
pub fn utility() -> Utility {
    Utility
}
