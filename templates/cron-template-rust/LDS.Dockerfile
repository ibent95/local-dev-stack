# LOCAL dev image (lds/docker-compose). Builds via the shared lds/rust-dev base.
# Rust is compiled, so there's no live-edit — `lds app restart` rebuilds.
# supercronic comes from the lds/rust-dev base (copied into the alpine runtime).
FROM lds/rust-dev:1.99 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked --bin job

FROM alpine:3.24
# The musl binary is dynamically linked against libgcc_s (unwinding).
RUN apk add --no-cache libgcc ca-certificates tzdata
COPY --from=build /usr/local/bin/supercronic /usr/local/bin/supercronic
WORKDIR /app
COPY --from=build /src/target/release/job /app/job
COPY crontab ./
CMD ["supercronic", "/app/crontab"]
