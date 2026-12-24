use std::process::Command;

/// Host-side convenience: `cargo run -- watch` delegates to cargo-watch.
///
/// The dev container already runs `cargo watch -x run`, so this subcommand is
/// for running on the host. `CARGO_WATCH_STARTED` stops the child from
/// re-entering the watch loop.
pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("CARGO_WATCH_STARTED").is_ok() {
        log::debug!("already running under cargo-watch, not nesting another watcher");
        return Ok(());
    }

    log::info!("starting cargo watch (src, config, bootstrap, templates, static/scss)");
    let status = Command::new("cargo")
        .args([
            "watch",
            // Bind mounts on Docker Desktop do not always forward inotify
            // events, so poll instead of relying on the OS watcher.
            "--poll",
            "-w",
            "src",
            "-w",
            "config",
            "-w",
            "bootstrap",
            "-w",
            "framework",
            "-w",
            "templates",
            "-w",
            "static/scss",
            "-w",
            "Cargo.toml",
            "-x",
            "run",
        ])
        .env("CARGO_WATCH_STARTED", "1")
        .status()?;

    if !status.success() {
        return Err(format!("cargo watch exited with {status}").into());
    }
    Ok(())
}
