# draw.io

**Profile** `drawio` · **toggle** `LDS_ENABLE_DRAWIO` · **image** `jgraph/drawio:31.6.1`

Self-hosted diagrams.net: architecture diagrams, flowcharts, UML — opened offline so nothing is uploaded.

| | |
| --- | --- |
| **From the host** | `localhost:4535` |
| **From `lds-network`** | `drawio:8080` |
| **Web UI** | `drawio.test` / `localhost:4535` |

## Quick start

```bash
# the dashboard links it with offline flags
http://drawio.test/?offline=1&https=0
```

## Data & reset

No volume — stateless.

Reset: `./lds.sh restart drawio`

## Notes

- Without `offline=1&https=0` the editor tries to reach the draw.io cloud for storage.
- Diagrams are saved to your file system or the browser — the container keeps no data.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
