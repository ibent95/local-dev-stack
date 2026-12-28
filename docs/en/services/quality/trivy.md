# Trivy

**Profile** `trivy` · **toggle** `LDS_ENABLE_TRIVY` · **image** `lds/nginx:1.30`

CVE/SCA scanner report viewer: scan a filesystem, a dependency tree or a container image, then read the HTML report in the browser.

| | |
| --- | --- |
| **From the host** | `localhost:4511` |
| **From `lds-network`** | `trivy:8080` |
| **Web UI** | `trivy.test` / `localhost:4511` |

## Quick start

```bash
# scan a folder
./lds.sh tools trivy .
# scan an image
./lds.sh tools trivy image myapp:latest

# view
start http://trivy.test
```

## Data & reset

Bind-mounted `data/trivy/` (reports + cache).

Reset: `rm -rf data/trivy/reports/*`

## Notes

- Like Semgrep, the scanner is its own one-shot profile (`trivy-scan`) and never auto-starts.
- The vulnerability DB is cached in `data/trivy/cache`, so repeated scans are fast.

- Knobs: `TRIVY_SCANNERS` (default `vuln,misconfig,secret,license`), `TRIVY_SEVERITY`, `TRIVY_IGNORE_UNFIXED=1` (actionable only), `TRIVY_DETECTION_PRIORITY=comprehensive`, and `TRIVY_EXIT_CODE=1` to fail CI (the report is written first).
- `./lds.sh tools trivy clear` resets the current report and metadata.
- Scans run through `docker run` so Windows drive-letter paths mount correctly.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
