# svc-template-slim

Slim **API** (micro-framework, php-fpm on `lds/php` + nginx, docroot `public/`),
routed at `http://svc-template-slim.test`. Code is included in `src/`.

> Web counterpart: `web-template-slim`.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose build
docker compose up -d              # http://svc-template-slim.test
```

The dev image installs Composer dependencies into a named `slim-vendor` volume
(`src/` is bind-mounted for live edits). After changing `composer.json` or
`composer.lock`, refresh the volume and restart:

```bash
docker compose run --rm app composer install
docker compose restart app
```

Edit `src/public/index.php`; add deps to `src/composer.json`.

## Production image

```bash
docker build --target prod -t svc-slim:prod .
```
