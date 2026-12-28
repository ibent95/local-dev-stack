# web-template-webman

Webman **web app** (workerman-based long-running PHP server — no php-fpm/nginx),
routed at `http://web-template-webman.test` (listens on :8787).

The Webman project is included in `src/` — no external scaffold step. The API
counterpart is `svc-template-webman`.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-webman.test
```

The dev container bind-mounts `src/` and keeps Composer's `vendor/` in a named
volume, so dependencies are installed once and code edits are live. Webman is a
long-running process: after changing a route/controller, restart the service:

```bash
docker compose restart webman
```

Endpoints:

- `/` — server-rendered HTML
- `/health` — JSON status

Layout:

```
src/composer.json              Webman 4 / Workerman 5
src/start.php                  entry point
src/config/route.php           routes
src/app/controller/            controllers
src/config/                    Webman configuration
```

## Production image

```bash
docker build --target prod -t my-webman:prod .
docker run --rm -p 8787:8787 my-webman:prod
```

The prod stage installs production dependencies and runs Webman on :8787. Put it
behind the LDS proxy (or your own TLS terminator) as usual.