# Code Review Graph (CRG)

**Profile** `crg` · **toggle** `LDS_ENABLE_CRG` · **image** `lds/nginx:1.30`

AI code-intelligence: scans a repository and renders an interactive D3 graph of files, symbols and dependencies, with an optional MCP server for assistants.

| | |
| --- | --- |
| **From the host** | `localhost:4530` |
| **From `lds-network`** | `crg:8080` |
| **Web UI** | `crg.test` / `localhost:4530` |

## Quick start

```bash
# scan a repo -> data/crg/reports/<name>/
./lds.sh tools crg .

# view
start http://crg.test
```

## Data & reset

Bind-mounted `data/crg/reports/`.

Reset: `rm -rf data/crg/reports/*`

## Notes

- The scanner image (`lds/crg`) is built from `configs/crg` — upstream ships no image — and runs as a one-shot, never auto-starting.
- The graph DB lives inside the scanned repo (`.code-review-graph/`, auto-gitignored), so re-scans are incremental.
- The MCP server and embeddings run on the host: `pip install code-review-graph`.

- `./lds.sh tools crg <path> myapp` names the report folder (`crg.test/myapp/`); without it the folder name is used.
- `./lds.sh tools crg clear` wipes every report from the viewer.
- Containerized MCP endpoint: `docker run -v <repo>:/src -w /src lds/crg:2.3.7 serve`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
