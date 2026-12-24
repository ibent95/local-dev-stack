# PostgreSQL

**Profile** `postgres` · **toggle** `LDS_ENABLE_POSTGRES` · **image** `dhi.io/postgres:18.4-alpine3.24`

PostgreSQL 18.4 — the shared relational database. Besides your own `app` database it hosts the metadata of most of the stack (`lds_superset`, `lds_metabase`, `lds_sonarqube`, `lds_keycloak`, `lds_plane`, …) created from `POSTGRES_INIT_SPECS`.

| | |
| --- | --- |
| **From the host** | `localhost:4401` |
| **From `lds-network`** | `postgres:5432` |
| **Web UI** | — |

## Quick start

```bash
postgres://app:app@postgres:5432/app

# from the host
psql -h 127.0.0.1 -p 4401 -U app app
```

## Data & reset

Named volume `postgres-data` (plus the init scripts bind-mounted from `configs/postgres/init/`).

Reset: `./lds.sh down postgres -v`

## Notes

- Add your own database on first use with `CREATE DATABASE myapp;` or drop a `.sql` file in `configs/postgres/init/` (runs only on an empty volume).
- Logical WAL is on, so Debezium can stream changes from it.
- Credentials: `POSTGRES_USER` / `POSTGRES_PASSWORD` / `POSTGRES_DB`; the extra databases come from the `POSTGRES_INIT_SPECS` list.

- WAL settings are `wal_level=logical`, `max_wal_senders=10`, `max_replication_slots=10` — the requirement for Debezium logical replication.
- First boot runs every `.sql` in `configs/postgres/init/` (empty volume only).

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
