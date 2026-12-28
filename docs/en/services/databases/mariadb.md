# MariaDB

**Profile** `mariadb` · **toggle** `LDS_ENABLE_MARIADB` · **image** `dhi.io/mariadb:11.8-debian13`

MariaDB 11.8 for projects that need MariaDB-specific features or a second MySQL-compatible engine next to `mysql`.

| | |
| --- | --- |
| **From the host** | `localhost:4406` |
| **From `lds-network`** | `mariadb:3306` |
| **Web UI** | — |

## Quick start

```bash
mysql://app:app@mariadb:3306/app

# from the host
mariadb -h 127.0.0.1 -P 4406 -u app -p app
```

## Data & reset

Named volume `mariadb-data`.

Reset: `./lds.sh down mariadb -v`

## Notes

- Credentials come from `MARIADB_DATABASE` / `MARIADB_USER` / `MARIADB_PASSWORD`; root is `MARIADB_ROOT_PASSWORD`.
- Independent from `mysql` — its own data volume, its own port, no shared state.

- Server defaults are forced: `--character-set-server=utf8mb4 --collation-server=utf8mb4_unicode_ci --skip-character-set-client-handshake` — the set ERPNext needs, which is why it can share this instance (`ERPNEXT_DB_TYPE=mariadb`).

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
