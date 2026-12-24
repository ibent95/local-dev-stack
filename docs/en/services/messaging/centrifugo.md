# Centrifugo

**Profile** `centrifugo` · **toggle** `LDS_ENABLE_CENTRIFUGO` · **image** `centrifugo/centrifugo:v5`

Centrifugo v5 — raw WebSocket channels with an admin UI, for the Centrifuge JS SDK. Runs in dev `--*_insecure` mode.

| | |
| --- | --- |
| **From the host** | `http://localhost:4441` |
| **From `lds-network`** | `centrifugo:8000` |
| **Web UI** | `centrifugo.test` (admin UI) |

## Quick start

```bash
CENTRIFUGO_URL=http://centrifugo:8000
CENTRIFUGO_API_KEY=<CENTRIFUGO_API_KEY>
CENTRIFUGO_TOKEN_HMAC_SECRET_KEY=<CENTRIFUGO_TOKEN_HMAC_SECRET_KEY>
```

## Data & reset

No volume — stateless.

Reset: `./lds.sh restart centrifugo`

## Notes

- Clients connect over WebSocket; the server publishes through the HTTP API (or server-side SDK) with the API key.
- Admin UI login: `CENTRIFUGO_ADMIN_PASSWORD`; browsing an origin other than the pinned one hits the same cookie/iframe issue as Keycloak.
- Stateless — no volume.

- Dev runs with `--admin_insecure --client_insecure --api_insecure`, so no JWTs are needed; turn those flags off to require auth.
- Caps: `CENTRIFUGO_MEM_LIMIT` (default `256m`), `CENTRIFUGO_CPUS` (default `0.50`).

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
