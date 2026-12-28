# DrawDB

**Profile** `drawdb` · **toggle** `LDS_ENABLE_DRAWDB` · **image** `ghcr.io/drawdb-io/drawdb:v1.7.0`

Browser ER/schema designer: draw tables and relations, then export SQL DDL for any of the stack databases.

| | |
| --- | --- |
| **From the host** | `localhost:4502` |
| **From `lds-network`** | `drawdb:80` |
| **Web UI** | — |

## Quick start

```bash
# open it — use localhost, NOT drawdb.test
start http://localhost:4502
```

## Data & reset

No volume — diagrams live in the browser.

Reset: `./lds.sh restart drawdb`

## Notes

- It needs `crypto.randomUUID`, which requires a secure context — `http://drawdb.test` does not provide one, `localhost` does.
- Diagrams are stored in the browser, not in a volume.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
