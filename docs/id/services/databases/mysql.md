# MySQL

**Profile** `mysql` · **toggle** `LDS_ENABLE_MYSQL` · **image** `dhi.io/mysql:8.4-debian13`

MySQL 8.4 (Docker Hardened Image) — database relasional default. Database `app` dan user `app` dibuat saat boot pertama oleh `mysql-init`, jadi project bisa langsung connect.

| | |
| --- | --- |
| **Dari host** | `localhost:4400` |
| **Dari `lds-network`** | `mysql:3306` |
| **UI web** | — |

## Mulai cepat

```bash
mysql://app:app@mysql:3306/app

# dari host
mysql -h 127.0.0.1 -P 4400 -u app -p app
```

## Data & reset

Named volume `mysql-data` (plus bind-mount `configs/mysql/init/`).

Reset: `./lds.sh down mysql -v`

## Catatan

- Binlog + GTID aktif, jadi CDC Debezium dari database ini bisa dipakai ([Kafka + Debezium](../messaging/kafka.md)).
- SQL tambahan taruh di `configs/mysql/init/` dan jalan pada boot pertama volume kosong; `mysql-init` juga membuat database/user `app` (entrypoint DHI mengabaikan `MYSQL_DATABASE`).
- Kredensial root: `MYSQL_ROOT_PASSWORD`. Kredensial app: `MYSQL_DATABASE` / `MYSQL_USER` / `MYSQL_PASSWORD`.

- Flag CDC persis `--log-bin --binlog-format=ROW --binlog-row-image=FULL --gtid-mode=ON` — kombinasi itulah yang diharapkan Debezium.
- Boot pertama menjalankan SQL di `configs/mysql/init/` (hanya volume kosong).

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
