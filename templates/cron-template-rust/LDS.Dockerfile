# LOCAL dev image (lds/docker-compose). Builds via the shared lds/rust-dev base.
# Rust is compiled, so there's no live-edit — `lds app restart` rebuilds.
# supercronic comes from the lds/rust-dev base (copied into the alpine runtime).
FROM lds/rust-dev:1.96 AS build
WORKDIR /src
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release --bin job

FROM alpine:3.20
RUN apk add --no-cache ca-certificates tzdata
COPY --from=build /usr/local/bin/supercronic /usr/local/bin/supercronic
WORKDIR /app
COPY --from=build /src/target/release/job /app/job
COPY crontab ./
CMD ["supercronic", "/app/crontab"]
