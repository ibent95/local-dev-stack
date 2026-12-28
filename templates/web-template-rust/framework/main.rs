//! Composition root. `cargo run` (no subcommand) serves the app; any other
//! subcommand is handled by `src/commands`.
use app::commands::{self, Cli};
use app::config;
use app::shared::logging;
use clap::Parser;

#[actix_web::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    // The APP_ENV-dependent filter only applies while RUST_LOG is empty, so a
    // deliberate `RUST_LOG=trace` still overrides it.
    logging::init_with_default(config::app::default_log_filter()?)?;

    match Cli::parse().command {
        Some(command) => commands::dispatch(command).await,
        None => app::commands::serve::run().await,
    }
}
