# Instatic (visual CMS)

**Profile** `instatic` · **toggle** `LDS_ENABLE_INSTATIC` · **image** `ghcr.io/corebunch/instatic:0.0.14`

Self-hosted visual website builder / CMS: drag-and-drop pages, publish, manage content — SQLite storage, no external service.

| | |
| --- | --- |
| **From the host** | `localhost:4528` |
| **From `lds-network`** | `instatic:3001` |
| **Web UI** | `instatic.test` / `localhost:4528` (admin `/admin`) |

## Quick start

```bash
# open the site, admin at /admin
start http://instatic.test/admin
```

## Data & reset

Bind-mounted `data/instatic/`.

Reset: `rm -rf data/instatic`

## Notes

- SQLite database and uploads live in `data/instatic/` (`data` + `uploads`).
- Pre-1.0 software: pin `INSTATIC_VERSION` and expect breaking changes between releases.
- `PUBLIC_ORIGIN` must match the URL you browse (`http://instatic.test`) or links/assets break.

- To leave SQLite for Postgres: create `lds_instatic` first (`./lds.sh db init postgres`), then set `INSTATIC_DATABASE_URL=postgres://app:app@postgres:5432/lds_instatic`.
- `INSTATIC_TRUSTED_PROXY_CIDRS=0.0.0.0/0` tells Instatic to trust the LDS edge proxy (dev only).
- The first visit creates the site and the owner account; the admin lives at `/admin`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
