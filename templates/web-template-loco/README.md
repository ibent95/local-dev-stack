# web-template-loco

Rust **web app** — [Loco](https://loco.rs/) (Rails-like framework on Axum +
SeaORM 2), server-rendered HTML with cargo-watch hot-reload, routed at
`http://web-template-loco.test`.

Loco gives you controllers, models, migrations, background workers, mailers
and tasks out of the box. This template is the generated Loco starter adapted
for local-dev-stack: it binds to `0.0.0.0:3000`, uses SQLite by default and
serves built-in health endpoints at `/_ping`, `/_health` and `/_readiness`.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-loco.test
```

First start compiles dependencies (slow). Edit `src/`, `config/` or `assets/`
and cargo-watch reruns.

## Generate code

```bash
cargo loco generate scaffold posts title:string content:text
cargo loco generate controller reports show publish
cargo loco generate model orders amount:float
cargo loco generate task cleanup_old_sessions
```

Run these in the container or with the Rust toolchain on the host. Migrations
are applied automatically on startup (`auto_migrate: true`).

## Production image

```bash
docker build --target prod -t my-loco:prod .
docker run --rm -p 3000:3000 -v "$PWD/data:/app/data" my-loco:prod
```
