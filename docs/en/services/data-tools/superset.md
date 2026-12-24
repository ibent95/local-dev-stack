# Apache Superset

**Profile** `superset` · **toggle** `LDS_ENABLE_SUPERSET` · **image** `dhi.io/superset:6.1-debian13`

BI platform for dashboards and SQL exploration. Metadata lives in the shared Postgres (`lds_superset`); first login is `admin` / `admin`.

| | |
| --- | --- |
| **From the host** | `localhost:4504` |
| **From `lds-network`** | `superset:8088` |
| **Web UI** | `superset.test` / `localhost:4504` |

## Quick start

```bash
# open and log in: admin / admin
start http://superset.test

# add a database: Settings -> Database Connections
# SQLAlchemy URI, from inside the network:
postgresql://app:app@postgres:5432/app
```

## Data & reset

Metadata in Postgres (`lds_superset`); bind-mounted `data/superset/` for config and cache.

Reset: `./lds.sh restart superset`

## Notes

- It self-initialises on first boot inside a venv (slow first start); no separate `superset init` step.
- Use in-network URIs for datasets: `postgres:5432`, `mysql:3306`, `trino:8080`.
- Config/cache/projects: `data/superset/`; the metadata DB survives `lds down superset`.


## Connect Superset to Trino

1. `./lds.sh up superset trino`
2. **Settings → Database Connections → + Database**, driver **Trino**
3. SQLAlchemy URI `trino://trino:8080/hive/default` (from the host: `trino://localhost:4451/hive/default`)
4. **Test Connection** → **Save**

The Trino Python driver is installed at Superset startup into the writable `/app/pythonpath` (the venv is root-owned), so there is no manual `pip install`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
