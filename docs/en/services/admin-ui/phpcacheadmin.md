# phpCacheAdmin

**Profile** `phpcacheadmin` · **toggle** `LDS_ENABLE_PHPCACHEADMIN` · **image** `robinn/phpcacheadmin:2.5.1`

Browser for Redis, Valkey and Memcached — key listing, TTLs, values, delete/flush. Wired to the stack instances through `PCA_*` variables.

| | |
| --- | --- |
| **From the host** | `localhost:4500` |
| **From `lds-network`** | `phpcacheadmin:80` |
| **Web UI** | `cache.test` / `localhost:4500` |

## Quick start

```bash
# open it (no login)
start http://localhost:4500
```

## Data & reset

No volume — configuration only.

Reset: `./lds.sh restart phpcacheadmin`

## Notes

- Servers are declared in `.env` as `PCA_REDIS_0_*` (Redis), `PCA_REDIS_1_*` (Valkey) and `PCA_MEMCACHED_0_*`.
- Flushing a DB here is immediate and irreversible — the stack caches have no password, so there is no second gate.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
