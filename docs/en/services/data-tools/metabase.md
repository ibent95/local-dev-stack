# Metabase

**Profile** `metabase` · **toggle** `LDS_ENABLE_METABASE` · **image** `metabase/metabase:v0.63.19.x`

Simpler BI alternative to Superset: point-and-click questions, no SQL required, dashboards for non-technical users.

| | |
| --- | --- |
| **From the host** | `localhost:4541` |
| **From `lds-network`** | `metabase:3000` |
| **Web UI** | `metabase.test` / `localhost:4541` |

## Quick start

```bash
# open it — the first visit runs the setup wizard (no default login)
start http://metabase.test
```

## Data & reset

Metadata in Postgres (`lds_metabase`); `data/metabase/` keeps the legacy H2 file.

Reset: `./lds.sh restart metabase`

## Notes

- The app database is the shared Postgres (`lds_metabase`), created from `POSTGRES_INIT_SPECS`; `data/metabase/` only holds the legacy H2 file.
- Its "add database" dialog is more forgiving than Superset: host `postgres`, port `5432`, database `app`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
