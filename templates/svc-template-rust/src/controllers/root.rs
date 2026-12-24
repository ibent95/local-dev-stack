use axum::Json;
use serde_json::{json, Value};

use crate::shared::utility::utility;

/// Backing services on the lds-network network: mysql:3306, postgres:5432,
/// redis:6379, kafka-broker:9092 ...
pub async fn index() -> Json<Value> {
    let host = std::env::var("HOSTNAME").unwrap_or_default();
    Json(utility().ok(
        json!({
            "service": "rust",
            "message": "Hello from Rust + axum",
            "hostname": host,
        }),
        "OK",
    ))
}
