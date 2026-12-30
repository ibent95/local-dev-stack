# web-template-slim

Slim **web app** (micro-framework, php-fpm on `lds/php` + nginx, docroot
`public/`, server-rendered HTML), routed at `http://web-template-slim.test`.
The Slim project is included at the project root using its native layout - no
`src/` wrapper around the app.

> API counterpart: `svc-template-slim`.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose build
docker compose up -d              # http://web-template-slim.test
```

The dev image installs Composer dependencies into a named `slim-vendor` volume
(the project root is bind-mounted for live edits). After changing
`composer.json` or `composer.lock`, refresh the volume and restart:

```bash
docker compose run --rm app composer install
docker compose restart app
```

Endpoints:

- `/` - server-rendered HTML (accepts `?name=`)
- `POST /greet` - validates the name and redirects back (`303 See Other`)
- `/health` - plain-text `ok`

Layout:

```
composer.json                    Slim 4 / PSR-7
composer.lock                    locked dependencies
public/index.php                 front controller (routes + controller)
public/static/                   static assets served from /static
templates/index.php              plain PHP view
```

Edit `public/index.php`, the view in `templates/index.php`, or the static
assets under `public/static/`. For a third-party template engine, add e.g.
`slim/twig-view` to `composer.json`.

## Production image

```bash
docker build --target prod -t web-slim:prod .
docker run --rm -p 8080:80 web-slim:prod
```
