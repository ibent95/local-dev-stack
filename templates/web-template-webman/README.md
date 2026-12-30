# web-template-webman

Webman **web app** (workerman-based long-running PHP server - no php-fpm/nginx),
routed at `http://web-template-webman.test` (listens on :8787).

The Webman project is included at the project root using Webman's native
layout - no `src/` wrapper and no external scaffold step. The API counterpart
is `svc-template-webman`.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-webman.test
```

The dev container bind-mounts the project root and keeps Composer's `vendor/`
in a named volume, so dependencies are installed once and code edits are live.
Webman is a long-running process: after changing a route/controller, restart
the service:

```bash
docker compose restart webman
```

After changing `composer.json` or `composer.lock`, refresh the vendor volume:

```bash
docker compose run --rm webman composer install
docker compose restart webman
```

Endpoints:

- `/` - server-rendered HTML (accepts `?name=`)
- `POST /greet` - validates the name and redirects back (`303 See Other`)
- `/health` - JSON status

Layout (Webman default):

```
app/                               controllers, views, processes
config/                            Webman configuration (route.php, app.php, ...)
public/                            public dir + static/ assets served from /static
support/                           framework bootstrap helpers
composer.json                      Webman 2 / Workerman 5
composer.lock                      locked dependencies
start.php                          entry point
windows.php                        Windows helper
```

## Production image

```bash
docker build --target prod -t my-webman:prod .
docker run --rm -p 8787:8787 my-webman:prod
```

The prod stage installs production dependencies and runs Webman on :8787. Put it
behind the LDS proxy (or your own TLS terminator) as usual.
