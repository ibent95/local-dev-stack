# PHP multi-project host

**Profile** `php` · **toggle** `LDS_ENABLE_PHP` · **image** `lds/php:8.4`

Satu container menjalankan php-fpm + nginx + supervisor dan melayani setiap folder di `PHP_PROJECTS_PATH` (default `./www`) sebagai `<folder>.test`, plus control panel, `/docs.php`, dan dua tool statis.

| | |
| --- | --- |
| **Dari host** | `http://localhost` / `<folder>.test` |
| **Dari `lds-network`** | `php:80` |
| **UI web** | `http://localhost` (control panel) · `/docs.php` |

## Mulai cepat

```bash
# buat project PHP biasa (tanpa compose)
./lds.sh new php mysite     # -> www/mysite, dilayani di http://mysite.test

# jalankan perintah di container
./lds.sh exec php php -v
```

## Data & reset

Project di-bind-mount (`PHP_PROJECTS_PATH`), jadi kode ada di disk Anda — tidak ada volume untuk dihapus.

Reset: `./lds.sh restart php`

## Catatan

- Docroot dideteksi otomatis: `public/` > `htdocs/` > root folder.
- Dashboard, docs (`docs/`), dan tools di-mount ke container yang sama; override php.ini ada di `configs/php/`.
- Untuk project framework pakai template (`./lds.sh new laravel mysite`) — template punya compose sendiri. Lihat [`06 · PHP projects`](../../06-php-multiproject.md).

- Image dibangun sekali dengan `./lds.sh build-bases` (`lds/php:${PHP_VERSION}`, default `8.4`); rebuild setelah mengubah file base di `configs/php/`.
- Toggle supervisord: `ENABLE_PHP` dan `ENABLE_NGINX` aktif, `ENABLE_CRON` mati.
- Container ini adalah catch-all vhost (`localhost` + regex `*.test`), jadi request yang tidak diklaim `VIRTUAL_HOST` lain akan mendarat di sini.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
