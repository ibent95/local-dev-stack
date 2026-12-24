# Memcached

**Profile** `memcached` · **toggle** `LDS_ENABLE_MEMCACHED` · **image** `dhi.io/memcached:1.6-debian13`

Memcached 1.6 — cache key/value tanpa persistensi, untuk app yang memakai protokol memcached (Laravel, Django, object cache WordPress).

| | |
| --- | --- |
| **Dari host** | `localhost:4404` |
| **Dari `lds-network`** | `memcached:11211` |
| **UI web** | — |

## Mulai cepat

```bash
MEMCACHED_SERVERS=memcached:11211

# dari host
telnet 127.0.0.1 4404
```

## Data & reset

Tanpa volume — stateless.

Reset: `./lds.sh restart memcached`

## Catatan

- Tidak ada yang bertahan setelah restart — memang hanya memori.
- Sidecar `memcached-exporter` mengisi Prometheus saat `monitoring` aktif.

- `MEMCACHED_MEMORY` (MB, default `64`) adalah batas memori keras.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
