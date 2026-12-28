# MariaDB

**Profile** `mariadb` · **toggle** `LDS_ENABLE_MARIADB` · **image** `dhi.io/mariadb:11.8-debian13`

MariaDB 11.8 untuk project yang butuh fitur khusus MariaDB, atau engine kompatibel MySQL kedua di samping `mysql`.

| | |
| --- | --- |
| **Dari host** | `localhost:4406` |
| **Dari `lds-network`** | `mariadb:3306` |
| **UI web** | — |

## Mulai cepat

```bash
mysql://app:app@mariadb:3306/app

# dari host
mariadb -h 127.0.0.1 -P 4406 -u app -p app
```

## Data & reset

Named volume `mariadb-data`.

Reset: `./lds.sh down mariadb -v`

## Catatan

- Kredensial dari `MARIADB_DATABASE` / `MARIADB_USER` / `MARIADB_PASSWORD`; root `MARIADB_ROOT_PASSWORD`.
- Terpisah dari `mysql` — volume, port, dan state sendiri.

- Default server dipaksa: `--character-set-server=utf8mb4 --collation-server=utf8mb4_unicode_ci --skip-character-set-client-handshake` — set yang dibutuhkan ERPNext, karena itu ERPNext bisa memakai instance ini (`ERPNEXT_DB_TYPE=mariadb`).

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
