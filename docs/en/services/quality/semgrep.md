# Semgrep

**Profile** `semgrep` · **toggle** `LDS_ENABLE_SEMGREP` · **image** `lds/nginx:1.30`

SAST findings dashboard: severity tiles, rule/file/tag breakdowns, facet filters, expandable findings with code snippets and a printable full report.

| | |
| --- | --- |
| **From the host** | `localhost:4505` |
| **From `lds-network`** | `semgrep:8080` |
| **Web UI** | `semgrep.test` / `localhost:4505` |

## Quick start

```bash
# scan a folder (writes data/semgrep/reports/report.sarif)
./lds.sh tools semgrep .

# view
start http://semgrep.test
```

## Data & reset

Bind-mounted `data/semgrep/reports/`.

Reset: `rm -rf data/semgrep/reports/*`

## Notes

- The scanner is a separate one-shot profile (`semgrep-scan`) pinned to `semgrep/semgrep`, so it never starts with the viewer.
- `SEMGREP_RULES` is a comma list (one `--config` each, default `p/default,p/security-audit`); `SEMGREP_SEVERITY` filters, `SEMGREP_ERROR=1` exits non-zero on findings.

- `./lds.sh tools semgrep clear` removes the current SARIF and scan metadata from the viewer.
- The wrapper uses `docker run` (not `docker compose run`) because Compose's `-v` parser splits on `:` in a Windows path like `D:\…`.
- The `auto` ruleset needs metrics **on** (it uploads project metadata to semgrep.dev to pick rules); registry packs are still fetched over the network at scan start.
- `./lds.sh up semgrep` only pre-pulls the scanner image — force it with `docker compose --profile semgrep-scan pull semgrep-scan`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
