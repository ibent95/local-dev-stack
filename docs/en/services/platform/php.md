# PHP multi-project host

**Profile** `php` · **toggle** `LDS_ENABLE_PHP` · **image** `lds/php:8.4`

One container runs php-fpm + nginx + supervisor and serves every folder under `PHP_PROJECTS_PATH` (default `./www`) as `<folder>.test`, plus the control panel, `/docs.php` and the two static tools.

| | |
| --- | --- |
| **From the host** | `http://localhost` / `<folder>.test` |
| **From `lds-network`** | `php:80` |
| **Web UI** | `http://localhost` (control panel) · `/docs.php` |

## Quick start

```bash
# create a plain PHP project (no compose file needed)
./lds.sh new php mysite     # -> www/mysite, served at http://mysite.test

# run a command inside the container
./lds.sh exec php php -v
```

## Data & reset

Projects are bind-mounted (`PHP_PROJECTS_PATH`), so code lives on your disk — no volume to wipe.

Reset: `./lds.sh restart php`

## Notes

- Docroot is auto-detected: `public/` > `htdocs/` > the folder root.
- The dashboard, docs (`docs/`) and tools are mounted into this same container; PHP ini overrides live in `configs/php/`.
- For a framework project use a template instead (`./lds.sh new laravel mysite`) — those run their own compose. See [`06 · PHP projects`](../../06-php-multiproject.md).

- The image is built once with `./lds.sh build-bases` (`lds/php:${PHP_VERSION}`, default `8.4`); rebuild after editing the base files in `configs/php/`.
- supervisord toggles: `ENABLE_PHP` and `ENABLE_NGINX` on, `ENABLE_CRON` off.
- This container is the catch-all vhost (`localhost` + regex `*.test`), so a request not claimed by a more specific `VIRTUAL_HOST` lands here.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
