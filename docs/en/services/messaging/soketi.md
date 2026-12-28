# Soketi (Pusher)

**Profile** `soketi` · **toggle** `LDS_ENABLE_SOKETI` · **image** `quay.io/soketi/soketi:1.6-16-alpine`

Soketi speaks the **Pusher protocol** — drop-in for Laravel Echo/Reverb or `pusher-js` clients without a Pusher account.

| | |
| --- | --- |
| **From the host** | `ws://localhost:4440` |
| **From `lds-network`** | `soketi:6001` |
| **Web UI** | — |

## Quick start

```bash
PUSHER_APP_ID=<SOKETI_APP_ID>
PUSHER_KEY=<SOKETI_APP_KEY>
PUSHER_SECRET=<SOKETI_APP_SECRET>
PUSHER_HOST=soketi          # from a container; localhost from the host
PUSHER_PORT=6001
PUSHER_USE_TLS=false
```

## Data & reset

No volume — stateless.

Reset: `./lds.sh restart soketi`

## Notes

- Stateless: no volume, nothing to reset — presence/channels exist only while clients are connected.
- Not interchangeable with Centrifugo or MQTT: each speaks a different client protocol.
- App credentials are the `SOKETI_APP_*` variables in `.env`.

- Also served as `ws.test` (`SOKETI_HOST`) through the proxy; caps `SOKETI_MEM_LIMIT` (default `256m`) and `SOKETI_CPUS` (`0.50`).
- Dev credentials are `SOKETI_APP_ID` / `SOKETI_APP_KEY` / `SOKETI_APP_SECRET` — override them before sharing anything.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
