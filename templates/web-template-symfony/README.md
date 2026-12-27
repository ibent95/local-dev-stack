# web-template-symfony

Symfony **web app** (php-fpm on `lds/php` + nginx, docroot `public/`, Twig +
assets via the `webapp` pack), routed at `http://web-template-symfony.test`.
The app is included at the project root, with the same layout as a
`symfony new` project (`composer.json`, `bin/`, `config/`, `public/`,
`src/`, `templates/`, `assets/`, `compose.yaml`) — Symfony 8.2.2 with the
webapp pack. The app core is installed; the runtime `.env` is a separate
decision that is not made here.

> API counterpart: `svc-template-symfony`.

## 1. Run

Requires PHP 8.6+ (the image is `lds/php:8.6`). The app core is the generated
Symfony project; the LDS-specific additions are the `app` service in
`compose.override.yaml`, the `Dockerfile`/`.dockerignore`, and this README.

The app's `.env` ships with default development values; real secrets and
environment-specific overrides belong in `.env.local` (ignored by git) or in
the vault (`bin/console secrets:set`). The `app` image has an entrypoint that
runs `composer install` only when `vendor/` is missing; AssetMapper build and
cache warmup are host steps (they hang on the Windows bind mount), so rebuild
them with `php bin/console asset:compile` + `cache:warmup` after pulling changes.

Once `.env` is provided:

```bash
docker compose up -d      # http://web-template-symfony.test
```

By default only the `app` service starts: `compose.yaml` defines an optional
Postgres service and `compose.override.yaml` adds its port, Mailpit, and the
LDS `app` service (php-fpm + nginx on `lds-network`). The optional services
are profile-gated; start them together with:

```bash
docker compose --profile database --profile mailer up -d
```

If `vendor/` is missing (fresh clone), run
`docker compose run --rm app composer install` once.

The homepage (`/`) is a welcome page. The raw `symfony new` skeleton has no
`/` route, so this template adds one; delete
`src/Controller/WelcomeController.php` and `templates/welcome.html.twig` if you
want the bare skeleton back. The profiler is available at `/_profiler` in dev.

## 2. Production image

Deferred with the `.env` decision. The Dockerfile currently has the dev stage
used by Compose; a prod stage will be added once the runtime env strategy is
chosen.