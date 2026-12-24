# HeadlessX (browser automation)

**Profile** `headlessx` · **toggle** `LDS_ENABLE_HEADLESSX` · **image** `local/local-dev-stack/headlessx-api:latest`

Undetected browser-automation platform (scraping, screenshots, PDFs, YouTube metadata) with a REST API and an MCP endpoint for AI tools.

| | |
| --- | --- |
| **From the host** | web `:4515` · API `:4516` · sidecars `:4517`/`:4519` |
| **From `lds-network`** | `headlessx-api:8000` · `headlessx-web:3000` |
| **Web UI** | `headlessx.test` / `localhost:4515` |

## Quick start

```bash
# web UI
start http://headlessx.test

# API from a container
http://headlessx-api:8000
```

## Data & reset

Named volumes `headlessx-browser-profile`, `headlessx-models`, `headlessx-yt-engine-tmp`; source in `data/headlessx`.

Reset: `./lds.sh down headlessx -v`

## Notes

- Built from source at `data/headlessx` (bind-mounted), so the first start compiles.
- Reuses the shared Postgres and Redis; browser profiles and models live in named volumes.
- Sidecars: `headlessx-html-to-md` (4517) and `headlessx-yt-engine` (4519).

- Every API route except health needs `x-api-key`: create keys in the dashboard's **API Keys** page (do not reuse the internal dashboard key for MCP).
- Secrets: `HEADLESSX_DASHBOARD_INTERNAL_API_KEY` and `HEADLESSX_CREDENTIAL_ENCRYPTION_KEY` ship as dev defaults — override them.
- Queues use the shared Redis logical DB `HEADLESSX_REDIS_DB` (default `4`).
- Google AI Search: playground → **Build Cookies** → browse once → **Stop Browser**; the session persists in the `headlessx-browser-profile` volume.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
