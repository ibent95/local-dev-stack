# Redis

**Profile** `redis` · **toggle** `LDS_ENABLE_REDIS` · **image** `dhi.io/redis:8.8-alpine3.24`

Redis 8.8 for cache, queues and sessions. **No password is configured**, so a URL without credentials works. Config: `configs/redis/redis.conf`.

| | |
| --- | --- |
| **From the host** | `localhost:4403` |
| **From `lds-network`** | `redis:6379` |
| **Web UI** | — |

## Quick start

```bash
REDIS_URL=redis://redis:6379/0

# from the host
redis-cli -h 127.0.0.1 -p 4403 ping
```

## Data & reset

Named volume `redis-data`.

Reset: `./lds.sh down redis -v`

## Notes

- Other profiles share this instance by logical DB: Plane uses DB 0, ERPNext 5 and 6, SnapOtter 7. Pick a free index for your app instead of assuming DB 0 is yours.
- It is a cache, not durable storage — do not keep app data here.
- A `redis-exporter` sidecar feeds Prometheus when `monitoring` is on.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
