# MySQL

**Profile** `mysql` · **toggle** `LDS_ENABLE_MYSQL` · **image** `dhi.io/mysql:8.4-debian13`

MySQL 8.4 (Docker Hardened Image) — the default relational database. The `app` database and `app` user are created on first boot by `mysql-init`, so a project can connect without any setup.

| | |
| --- | --- |
| **From the host** | `localhost:4400` |
| **From `lds-network`** | `mysql:3306` |
| **Web UI** | — |

## Quick start

```bash
mysql://app:app@mysql:3306/app

# from the host
mysql -h 127.0.0.1 -P 4400 -u app -p app
```

## Data & reset

Named volume `mysql-data` (plus the bind-mounted `configs/mysql/init/`).

Reset: `./lds.sh down mysql -v`

## Notes

- Binlog + GTID are enabled, so Debezium CDC out of this database works ([Kafka + Debezium](../messaging/kafka.md)).
- Extra SQL goes in `configs/mysql/init/` and runs on the first boot of an empty volume; `mysql-init` also creates the `app` database/user (the DHI entrypoint ignores `MYSQL_DATABASE`).
- Root credentials: `MYSQL_ROOT_PASSWORD`. App credentials: `MYSQL_DATABASE` / `MYSQL_USER` / `MYSQL_PASSWORD`.

- CDC flags are exactly `--log-bin --binlog-format=ROW --binlog-row-image=FULL --gtid-mode=ON` — that combination is what Debezium expects.
- First boot runs the SQL in `configs/mysql/init/` (empty volume only).

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
