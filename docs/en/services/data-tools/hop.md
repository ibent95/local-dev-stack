# Apache Hop

**Profile** `hop` · **toggle** `LDS_ENABLE_HOP` · **image** `apache/hop-web:2.18.1`

Web ETL designer (pipelines + workflows) for the Apache Hop engine. Projects are plain folders on disk, so pipelines stay in git.

| | |
| --- | --- |
| **From the host** | `localhost:4503` |
| **From `lds-network`** | `hop:8080` |
| **Web UI** | `hop.test` / `localhost:4503` (at `/ui`) |

## Quick start

```bash
# create a Hop project folder
./lds.sh new hop orders     # -> data/hop/projects/orders, registered on `up`

# open the designer
start http://hop.test/ui
```

## Data & reset

Bind-mounted `data/hop/`.

Reset: `./lds.sh restart hop`

## Notes

- Served at `/ui`; no login; session timeout disabled.
- Each subfolder of `HOP_PROJECTS_PATH` is registered as a project by `hop-register` (auto-run on `lds up hop`).
- MySQL/Postgres/MariaDB/Oracle/MSSQL/Trino JDBC drivers are mounted from `assets/jdbc/`.
- Pipelines, workflows, connections and audit data are bind-mounted under `data/hop/`.

- `/ui` has **no** trailing slash — `/ui/` is a 404.
- `HOP_MYSQL_DRIVER` (in `.env`) points at the Connector/J jar mounted from `assets/jdbc/`; MySQL is the one driver Hop does not bundle. Postgres needs nothing; MongoDB/Redis have no JDBC driver at all.
- Config and audit data are separate mounts: `data/hop/config` and `data/hop/audit`.
- Use the `apache/hop-web` image — `apache/hop` is the headless server and forces HTTP Basic auth (`cluster`/`cluster`).

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
