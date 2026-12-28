# =============================================================================
# Loco web app - live reload via cargo-watch, from the shared base lds/rust-dev.
#   dev  : docker compose up -d        (bind-mounted source, cargo-watch)
#   prod : docker build --target prod  (release binary, templates compiled in)
# =============================================================================
FROM lds/rust-dev:1.99 AS dev
WORKDIR /app
COPY . .
# Keep the SQLite file and cache in a writable directory.
RUN mkdir -p /app/data
EXPOSE 3000
# Docker Desktop bind mounts do not reliably forward inotify events, so poll.
CMD ["cargo", "watch", "--poll", "-w", "src", "-w", "config", "-w", "assets", "-w", "migration", "-w", "Cargo.toml", "-x", "run -- start"]

# --- prod: compile the app, then ship a small runtime image ----------------
FROM lds/rust-dev:1.99 AS build
WORKDIR /app
COPY . .
RUN cargo build --release

FROM alpine:3.24 AS prod
RUN apk add --no-cache libgcc ca-certificates
WORKDIR /app
COPY --from=build --chown=1000:1000 /app/target/release/server ./server
COPY --from=build --chown=1000:1000 /app/assets ./assets
COPY --from=build --chown=1000:1000 /app/config ./config
RUN mkdir -p /app/data && chown -R 1000:1000 /app
ENV APP_ENV=production
ENV PORT=3000
ENV BINDING=0.0.0.0
EXPOSE 3000
USER 1000:1000
CMD ["./server", "start"]
