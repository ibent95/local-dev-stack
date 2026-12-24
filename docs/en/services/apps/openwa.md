# OpenWA (WhatsApp gateway)

**Profile** `openwa` · **toggle** `LDS_ENABLE_OPENWA` · **image** `ghcr.io/rmyndharis/openwa:latest`

Self-hosted WhatsApp API gateway for testing message flows: scan the QR once, then send through the REST API.

| | |
| --- | --- |
| **From the host** | `localhost:4507` |
| **From `lds-network`** | `openwa:2785` |
| **Web UI** | `openwa.test` / `localhost:4507` |

## Quick start

```bash
# open the dashboard and scan the QR
start http://openwa.test

# API key
API_MASTER_KEY=<OPENWA key from .env>
```

## Data & reset

Named volume `openwa-data`; metadata in Postgres (`lds_openwa`).

Reset: `./lds.sh down openwa -v`

## Notes

- Sessions and media persist in the `openwa-data` volume.
- Uses the shared Postgres (`lds_openwa`) and optionally Redis.
- It talks to WhatsApp servers, so it is the one profile that needs internet access.

- The API key is `OPENWA_MASTER_KEY` (dev default `openwa-dev-master-key-change-me`) — change it before exposing the stack.
- Redis is optional and off by default (`OPENWA_REDIS_ENABLED=false`).
- Its database is `lds_openwa` on the shared Postgres.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
