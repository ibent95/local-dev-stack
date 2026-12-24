# Redis

**Profile** `redis` · **toggle** `LDS_ENABLE_REDIS` · **image** `dhi.io/redis:8.8-alpine3.24`

Redis 8.8 untuk cache, queue, dan session. **Tidak ada password**, jadi URL tanpa kredensial langsung jalan. Config: `configs/redis/redis.conf`.

| | |
| --- | --- |
| **Dari host** | `localhost:4403` |
| **Dari `lds-network`** | `redis:6379` |
| **UI web** | — |

## Mulai cepat

```bash
REDIS_URL=redis://redis:6379/0

# dari host
redis-cli -h 127.0.0.1 -p 4403 ping
```

## Data & reset

Named volume `redis-data`.

Reset: `./lds.sh down redis -v`

## Catatan

- Profile lain berbagi instance ini lewat logical DB: Plane memakai DB 0, ERPNext 5 dan 6, SnapOtter 7. Pilih index yang masih kosong, jangan anggap DB 0 milik Anda.
- Ini cache, bukan penyimpanan permanen — jangan simpan data aplikasi di sini.
- Sidecar `redis-exporter` mengisi Prometheus saat `monitoring` aktif.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
