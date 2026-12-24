# LDS Analytics

**Profile** `analytics` · **toggle** `LDS_ENABLE_ANALYTICS` · **image** `local/local-dev-stack/analytics-api:latest`

Self-hosted, cookie-free web analytics (page views, referrers, sessions) for your local projects — no third-party tracker.

| | |
| --- | --- |
| **From the host** | UI `localhost:4521` · API `localhost:4520` |
| **From `lds-network`** | `analytics-api:3001` |
| **Web UI** | `lds-analytics.test` / `localhost:4521` |

## Quick start

```bash
# open the dashboard
start http://lds-analytics.test

# the tracker/API lives at
http://localhost:4520
```

## Data & reset

Data in the shared Postgres; no project volume.

Reset: `./lds.sh restart analytics`

## Notes

- Two containers: `analytics-api` (port 3001, stores in the shared Postgres) and `analytics-ui` (port 4173).
- Add a site in the UI, then paste its snippet into the project you want to measure.

- DB bootstrap runs `analytics-init` → `postgres-init` automatically when the profile starts.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
