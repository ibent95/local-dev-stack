# Memcached

**Profile** `memcached` · **toggle** `LDS_ENABLE_MEMCACHED` · **image** `dhi.io/memcached:1.6-debian13`

Memcached 1.6 — a plain key/value cache with no persistence, for apps that speak the memcached protocol (Laravel, Django, WordPress object cache).

| | |
| --- | --- |
| **From the host** | `localhost:4404` |
| **From `lds-network`** | `memcached:11211` |
| **Web UI** | — |

## Quick start

```bash
MEMCACHED_SERVERS=memcached:11211

# from the host
telnet 127.0.0.1 4404
```

## Data & reset

No volume — stateless.

Reset: `./lds.sh restart memcached`

## Notes

- Nothing survives a restart — it is memory only, by design.
- A `memcached-exporter` sidecar feeds Prometheus when `monitoring` is on.

- `MEMCACHED_MEMORY` (MB, default `64`) is the hard memory cap.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
