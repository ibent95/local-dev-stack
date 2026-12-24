pub use log::{debug, error, info, trace, warn};

/// Initialize application and Actix request logging from `RUST_LOG`.
///
/// `RUST_LOG` wins when it holds a non-empty filter; otherwise the caller's
/// default applies, which `framework/main.rs` derives from `APP_ENV`.
pub fn init() -> Result<(), log::SetLoggerError> {
    init_with_default("info")
}

/// [`init`] with an explicit fallback filter for an unset `RUST_LOG`.
pub fn init_with_default(default_filter: &str) -> Result<(), log::SetLoggerError> {
    let mut builder = env_logger::Builder::new();
    match std::env::var("RUST_LOG") {
        Ok(value) if !value.trim().is_empty() => builder.parse_filters(value.trim()),
        _ => builder.parse_filters(default_filter),
    };
    builder.try_init()
}
