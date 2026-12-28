# Penpot

**Profile** `penpot` · **toggle** `LDS_ENABLE_PENPOT` · **image** `penpotapp/frontend:2.17.0`

Open-source design and prototyping tool (Figma alternative) — create teams, design and share prototypes, all local.

| | |
| --- | --- |
| **From the host** | `localhost:4518` |
| **From `lds-network`** | `penpot-frontend:8080` |
| **Web UI** | `penpot.test` / `localhost:4518` |

## Quick start

```bash
# open it and register a local account
start http://penpot.test
```

## Data & reset

Bind-mounted `data/penpot/assets/`; metadata in Postgres (`lds_penpot`).

Reset: `./lds.sh down penpot -v`

## Notes

- Three containers: frontend, backend and exporter; assets on `data/penpot/assets/`.
- Database is the shared Postgres (`lds_penpot`), cache is Valkey, so `penpot` pulls in those profiles.
- Registration is enabled in the dev flags — accounts are local only.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
