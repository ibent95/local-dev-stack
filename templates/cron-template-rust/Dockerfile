# =============================================================================
# cron-template-rust — scheduled job (Rust) via supercronic. CLOUD/default image.
# Compiled: build stage produces a binary, supercronic runs it. supercronic is
# vendored (./bin/supercronic) — no network at build.
# =============================================================================
FROM rust:1.96-alpine AS build
WORKDIR /src
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release --bin job

FROM alpine:3.20
RUN apk add --no-cache ca-certificates tzdata
COPY bin/supercronic /usr/local/bin/supercronic
RUN chmod +x /usr/local/bin/supercronic
WORKDIR /app
COPY --from=build /src/target/release/job /app/job
COPY crontab ./
CMD ["supercronic", "/app/crontab"]
