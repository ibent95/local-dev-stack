# cron-template-rust

Scheduled job (CronJob-style) in **Rust**, via supercronic. No web server.
Compiled: the image builds `src/main.rs` into a binary, then supercronic runs it
on schedule (no recompile per run).

```bash
lds new cron-rust my-job        # scaffold into RUST_PROJECTS_PATH
cd <dir> && lds app start
lds app logs
```

Edit `crontab` (schedule) and `src/main.rs` (the task); add crates to
`Cargo.toml`. On `lds-network`. Rebuild on change: `lds app restart`.
