# phpCacheAdmin

**Profile** `phpcacheadmin` · **toggle** `LDS_ENABLE_PHPCACHEADMIN` · **image** `robinn/phpcacheadmin:2.5.1`

Browser untuk Redis, Valkey, dan Memcached — daftar key, TTL, value, hapus/flush. Terhubung ke instance stack lewat variabel `PCA_*`.

| | |
| --- | --- |
| **Dari host** | `localhost:4500` |
| **Dari `lds-network`** | `phpcacheadmin:80` |
| **UI web** | `cache.test` / `localhost:4500` |

## Mulai cepat

```bash
# buka (tanpa login)
start http://localhost:4500
```

## Data & reset

Tanpa volume — hanya konfigurasi.

Reset: `./lds.sh restart phpcacheadmin`

## Catatan

- Server dideklarasikan di `.env` sebagai `PCA_REDIS_0_*` (Redis), `PCA_REDIS_1_*` (Valkey), dan `PCA_MEMCACHED_0_*`.
- Flush DB di sini langsung dan tidak bisa dibatalkan — cache stack tanpa password, jadi tidak ada pengaman kedua.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
