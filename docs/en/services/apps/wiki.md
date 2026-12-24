# LDS Wiki

**Profile** `wiki` · **toggle** `LDS_ENABLE_WIKI` · **image** `local/local-dev-stack/wiki-api:latest`

Markdown wiki for project notes and runbooks — pages, search and history, stored in the shared Postgres.

| | |
| --- | --- |
| **From the host** | UI `localhost:4525` · API `localhost:4524` |
| **From `lds-network`** | `wiki-api:3003` |
| **Web UI** | `lds-wiki.test` / `localhost:4525` |

## Quick start

```bash
# open the wiki
start http://lds-wiki.test

# API
http://localhost:4524
```

## Data & reset

Data in the shared Postgres.

Reset: `./lds.sh restart wiki`

## Notes

- `wiki-api` (3003) + `wiki-ui` (4175).
- Good place for the service notes a team keeps re-explaining.

- DB bootstrap runs `wiki-init` → `postgres-init` automatically when the profile starts.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
