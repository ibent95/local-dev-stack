pub use log::{debug, error, info, trace, warn};

/// Initialize application logging from `RUST_LOG`, falling back to the
/// level resolved from `LOG_LEVEL` / `APP_ENV` when `RUST_LOG` is unset or
/// empty.
pub fn init_with_default(default_filter: &str) -> Result<(), log::SetLoggerError> {
    let mut builder = env_logger::Builder::new();
    match std::env::var("RUST_LOG") {
        Ok(value) if !value.trim().is_empty() => builder.parse_filters(value.trim()),
        _ => builder.parse_filters(default_filter),
    };
    builder.try_init()
}
