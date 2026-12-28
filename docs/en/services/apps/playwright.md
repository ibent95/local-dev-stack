# Playwright (E2E)

**Profile** `playwright` · **toggle** `LDS_ENABLE_PLAYWRIGHT` · **image** `mcr.microsoft.com/playwright:v1.62.1-noble`

Warm E2E test runner with browsers preinstalled, plus a report viewer for the HTML output.

| | |
| --- | --- |
| **From the host** | report `:4526` · UI mode `:4527` |
| **From `lds-network`** | `playwright-report:8080` |
| **Web UI** | `playwright.test` / `localhost:4526` |

## Quick start

```bash
./lds.sh up playwright                             # runner + report viewer
./lds.sh playwright init myapp http://myapp.test   # scaffold data/playwright/projects/myapp
./lds.sh playwright run myapp                      # run its tests -> HTML report
./lds.sh playwright codegen http://myapp.test      # record tests (needs a TTY)
./lds.sh playwright ui myapp                       # UI Mode on http://localhost:4527
./lds.sh playwright shell                          # shell inside the runner
```

## Data & reset

Bind-mounted `data/playwright/`.

Reset: `rm -rf data/playwright/reports/*`

## Notes

- Projects live in `data/playwright/projects/`, HTML reports in `data/playwright/reports/` (served by the viewer).
- UI Mode on port 4527 for step-through debugging.
- Tests reach `*.test` apps through the network, so use `http://myapp.test` inside the container.

- `init` pins `@playwright/test` to the runner image's Playwright version and rewrites the target URL.
- The first `run` does `npm install` inside the container; browsers are already in the image, so no `npx playwright install`.
- Reports land in `data/playwright/reports/<name>/` and are served at `playwright.test/<name>`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
