/// Liveness probe used by the stack healthchecks.
pub async fn health() -> &'static str {
    "ok"
}
