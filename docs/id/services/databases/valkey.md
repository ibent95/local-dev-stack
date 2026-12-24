# Valkey

**Profile** `valkey` · **toggle** `LDS_ENABLE_VALKEY` · **image** `valkey/valkey:8.1-alpine`

Valkey 8.1 — fork Redis dari Linux Foundation, kompatibel protokol. Dipakai Penpot; tersedia untuk project Anda sebagai instance cache kedua.

| | |
| --- | --- |
| **Dari host** | `localhost:4405` |
| **Dari `lds-network`** | `valkey:6379` |
| **UI web** | — |

## Mulai cepat

```bash
VALKEY_URL=redis://valkey:6379/0

# dari host
valkey-cli -h 127.0.0.1 -p 4405 ping
```

## Data & reset

Named volume `valkey-data`.

Reset: `./lds.sh down valkey -v`

## Catatan

- Tanpa password, persistensi AOF aktif (`--appendonly yes`).
- Library client Redis apa pun tetap jalan — hanya nama host yang berbeda.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
