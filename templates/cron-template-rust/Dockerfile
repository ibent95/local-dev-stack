# =============================================================================
# cron-template-rust — scheduled job (Rust) via supercronic. CLOUD/default image.
# Compiled: build stage produces a binary, supercronic runs it. supercronic is
# vendored (./bin/supercronic) — no network at build.
# =============================================================================
FROM rust:1.99-alpine AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked --bin job

FROM alpine:3.24
# The musl binary is dynamically linked against libgcc_s (unwinding).
RUN apk add --no-cache libgcc ca-certificates tzdata
COPY bin/supercronic /usr/local/bin/supercronic
RUN chmod +x /usr/local/bin/supercronic
WORKDIR /app
COPY --from=build /src/target/release/job /app/job
COPY crontab ./
CMD ["supercronic", "/app/crontab"]
