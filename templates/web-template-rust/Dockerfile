# =============================================================================
# Rust web app - live reload via cargo-watch, from the shared base lds/rust-dev.
#   dev  : docker compose up -d        (bind-mounted source, cargo-watch)
#   prod : docker build --target prod  (release binary, templates compiled in)
# =============================================================================
FROM lds/rust-dev:1.96 AS dev
WORKDIR /app
COPY . .
EXPOSE 3000
# Docker Desktop bind mounts do not reliably forward inotify events, so poll.
# Only static/scss is watched: build.rs compiles it to static/css/style.css.
# JavaScript and generated CSS are served from disk, so a browser refresh is
# enough for those (no Rust restart required).
CMD ["cargo", "watch", "--poll", "-w", "src", "-w", "config", "-w", "bootstrap", "-w", "migrations", "-w", "framework", "-w", "templates", "-w", "static/scss", "-w", "Cargo.toml", "-x", "run"]

# --- prod: compile the dependencies once, then the actual app ----------------
FROM lds/rust-dev:1.96 AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY framework/build.rs framework/build.rs
# Stub the crate roots so this layer only pays for the dependency graph. The
# build script tolerates the missing source trees and recreates the module
# directories; `COPY . .` below replaces everything with the real sources.
RUN mkdir -p src framework \
    && printf 'pub fn placeholder() {}\n' > src/lib.rs \
    && printf 'fn main() {}\n' > framework/main.rs \
    && cargo build --release \
    && rm -rf src framework
COPY . .
# Docker restores the build-context mtimes, which can be older than the stub
# artifacts, so Cargo would consider the real sources up to date and ship the
# stub binary. Touching them forces the crate and the route-generating build
# script to run again while the dependency layer stays cached.
RUN find src framework config bootstrap -type f -name '*.rs' -exec touch {} + \
    && cargo build --release

# Static musl binary; askama embeds templates, so only ./static ships alongside.
FROM alpine:3.24 AS prod
# The musl binary is dynamically linked against libgcc_s (unwinding).
RUN apk add --no-cache libgcc ca-certificates
WORKDIR /app
COPY --from=build --chown=1000:1000 /app/target/release/server ./server
COPY --from=build --chown=1000:1000 /app/static ./static
# SQLite, file cache and local storage live here by default; mount for persistence.
RUN mkdir -p /app/data && chown -R 1000:1000 /app
# The release image is always production unless -e APP_ENV overrides it.
ENV APP_ENV=production
ENV PORT=3000
EXPOSE 3000
USER 1000:1000
CMD ["./server"]
