# SonarQube

**Profile** `sonarqube` · **toggle** `LDS_ENABLE_SONARQUBE` · **image** `sonarqube:community`

Code quality server (bugs, smells, coverage, duplication, quality gates) with a one-shot scanner and a printable full report on the control panel.

| | |
| --- | --- |
| **From the host** | `localhost:4544` (MCP `:4549`) |
| **From `lds-network`** | `sonarqube:9000` |
| **Web UI** | `sonarqube.test` / `localhost:4544` |

## Quick start

```bash
# scan a folder
./lds.sh tools sonar .
# printable report
start http://localhost/sonar-report.php
```

## Data & reset

Bind-mounted `data/sonarqube/`; metadata in Postgres (`lds_sonarqube`).

Reset: `./lds.sh restart sonarqube`

## Notes

- Browsing is login-free by default (`SONARQUBE_FORCE_AUTH=false` → anonymous read-only); admin actions and scans still authenticate.
- Metadata is the shared Postgres `lds_sonarqube`; Elasticsearch bootstrap checks are disabled for Docker Desktop.
- `sonarqube-init` reconciles the admin password with `SONAR_ADMIN_PASSWORD` on every `up`; `./lds.sh tools sonar token|reset` refreshes the scanner token or restores `admin/admin`.
- Project key: `[key]` argument > `SONAR_PROJECT_KEY` > folder name.
- The same profile brings the read-only SonarQube MCP server on `127.0.0.1:4549/mcp` for editors.

## SonarQube MCP

Profile `sonarqube` also starts the official **SonarSource MCP server**, so
editor agents (Zed, Claude Code, Cursor, Codex…) can query this SonarQube
without leaving the editor.

- **Image:** `sonarsource/sonarqube-mcp` (Sonar Source-Available License 1.0 —
  not an OSI licence, see `18-credits.md`).
- **Transport:** Streamable HTTP, loopback only:
  `http://127.0.0.1:4549/mcp` (also served as `sonarqube-mcp.test`).
- **Auth:** Bearer token from `SONARQUBE_TOKEN` (set from `SONAR_TOKEN`);
  `SONARQUBE_READ_ONLY=true` keeps agents from changing issue status.
- **Health:** `http://127.0.0.1:4549/health` (the only unauthenticated route).

```json
// Zed: %APPDATA%/Zed/settings.json (Windows) or ~/.config/zed/settings.json
{
  "context_servers": {
    "sonarqube": {
      "url": "http://127.0.0.1:4549/mcp",
      "env": { "SONAR_TOKEN": "<SONAR_TOKEN from .env>" }
    }
  }
}
```

```bash
curl -sS -m 15 -X POST http://127.0.0.1:4549/mcp \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json,text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"verify","version":"1.0"}}}'
# expect 200 + {"result":{"capabilities":… — a 401 means the token is missing
```

It needs the SonarQube server healthy first, so give a cold start ~30 s and
check `lds ps` shows `lds-sonarqube-mcp` **healthy**.

- Knobs: `SONAR_SOURCES` (scan a subdirectory), `SONAR_EXCLUSIONS`, `SONAR_QUALITYGATE_WAIT=1` (the scanner exits `3` when the gate fails), `SONARQUBE_MEM_LIMIT` (default `4g`).
- `SONAR_ES_BOOTSTRAP_CHECKS_DISABLE=true` because Docker Desktop cannot raise `vm.max_map_count`; set it `false` on a native Linux host to enforce the check.
- `data/sonarqube/{data,logs,extensions}` must be writable by uid `1000` on Linux.
- Community Build limits: single branch, no PR decoration, no Rust analysis.
- There is no built-in PDF export — use the printable `http://localhost/sonar-report.php`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
