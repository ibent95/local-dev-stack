# Valkey

**Profile** `valkey` · **toggle** `LDS_ENABLE_VALKEY` · **image** `valkey/valkey:8.1-alpine`

Valkey 8.1 — the Linux Foundation Redis fork, protocol-compatible. Used by Penpot; available to your projects as a second cache instance.

| | |
| --- | --- |
| **From the host** | `localhost:4405` |
| **From `lds-network`** | `valkey:6379` |
| **Web UI** | — |

## Quick start

```bash
VALKEY_URL=redis://valkey:6379/0

# from the host
valkey-cli -h 127.0.0.1 -p 4405 ping
```

## Data & reset

Named volume `valkey-data`.

Reset: `./lds.sh down valkey -v`

## Notes

- No password, AOF persistence on (`--appendonly yes`).
- Any Redis client library works unchanged — only the host name differs.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
