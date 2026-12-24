# =============================================================================
# Rust API — live reload via cargo-watch, from the shared base lds/rust-dev.
# =============================================================================
FROM lds/rust-dev:1.96 AS dev
WORKDIR /app
COPY . .
EXPOSE 3000
CMD ["cargo", "watch", "--poll", "-w", "src", "-w", "config", "-w", "bootstrap", "-w", "Cargo.toml", "-x", "run"]
