//! Composition root. `cargo run` serves the API; the wiring lives in
//! `src/commands/serve.rs`.
use app::commands;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    commands::serve::run().await
}
