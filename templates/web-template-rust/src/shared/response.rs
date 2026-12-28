use serde::Serialize;
use serde_json::{json, Value};

/// Build JSON response envelopes.
pub struct Response;

impl Response {
    /// Build a 200 envelope.
    pub fn ok<T: Serialize>(&self, data: T, message: &str) -> Value {
        json!({ "data": data, "message": message, "status": 200 })
    }

    /// Build a 201 envelope.
    pub fn created<T: Serialize>(&self, data: T, message: &str) -> Value {
        json!({ "data": data, "message": message, "status": 201 })
    }

    /// Build an envelope without data.
    pub fn error(&self, message: &str, status: u16) -> Value {
        json!({ "message": message, "status": status })
    }
}
