# LDS Tasks

**Profile** `tasks` · **toggle** `LDS_ENABLE_TASKS` · **image** `local/local-dev-stack/tasks-api:latest`

Small issue/task board for local work — projects, columns and cards, backed by the shared Postgres.

| | |
| --- | --- |
| **From the host** | UI `localhost:4523` · API `localhost:4522` |
| **From `lds-network`** | `tasks-api:3002` |
| **Web UI** | `lds-tasks.test` / `localhost:4523` |

## Quick start

```bash
# open the board
start http://lds-tasks.test

# API
http://localhost:4522
```

## Data & reset

Data in the shared Postgres.

Reset: `./lds.sh restart tasks`

## Notes

- `tasks-api` (3002) holds the REST API, `tasks-ui` (4173→4174) the board.
- It is also the example app used by the Prometheus scrape-job comment in `configs/prometheus/prometheus.yml` (`targets: ["tasks-api:3002"]`).

- DB bootstrap runs `tasks-init` → `postgres-init` automatically when the profile starts.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
