# Oracle Database Free

**Profile** `oracle` · **toggle** `LDS_ENABLE_ORACLE` · **image** `gvenzl/oracle-free:23.26.2-slim`

Oracle Database 23ai Free (gvenzl image) — the PL/SQL target, with Oracle Enterprise Manager Express on the second port.

| | |
| --- | --- |
| **From the host** | `localhost:4408` (EM Express `:4409`) |
| **From `lds-network`** | `oracle:1521` |
| **Web UI** | — |

## Quick start

```bash
# from a container
sqlplus app/$ORACLE_PASSWORD@oracle:1521/FREEPDB1

# from the host
sqlplus app/$ORACLE_PASSWORD@localhost:4408/FREEPDB1
```

## Data & reset

Named volume `oracle-data`.

Reset: `./lds.sh down oracle -v`

## Notes

- First boot takes several minutes: the image creates the database, so wait for the healthcheck instead of restarting.
- The pluggable database is `FREEPDB1`; `ORACLE_DATABASE` / `ORACLE_USER` / `ORACLE_PASSWORD` create the app schema.
- EM Express: `http://localhost:4409/em`.

- `ORACLE_PASSWORD` is required and sets `SYS`/`SYSTEM` (dev default `Oracle-dev-2024!`); `ORACLE_USER` (default `app`) is the app schema.
- First boot creates the database (~1–2 min, several GB of disk); the container runs as uid `54321`, so on Linux the `oracle-data` volume must be writable by that uid.
- `23-slim` floats the 23.x major instead of pinning `23.26.2-slim`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
