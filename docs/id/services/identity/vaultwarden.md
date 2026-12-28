# Vaultwarden

**Profile** `vaultwarden` · **toggle** `LDS_ENABLE_VAULTWARDEN` · **image** `vaultwarden/server:1.34.3`

Password manager kompatibel Bitwarden — simpan secret dev yang dibutuhkan project Anda, dengan extension browser dan CLI resmi mengarah ke sini.

| | |
| --- | --- |
| **Dari host** | `localhost:4506` |
| **Dari `lds-network`** | `vaultwarden:80` |
| **UI web** | `vaultwarden.test` / `localhost:4506` |

## Mulai cepat

```bash
# URL server untuk client / extension
http://vaultwarden.test

# panel admin (token = VAULTWARDEN_ADMIN_TOKEN)
http://vaultwarden.test/admin
```

## Data & reset

Bind-mount `data/vaultwarden/`.

Reset: `rm -rf data/vaultwarden`

## Catatan

- `VAULTWARDEN_SIGNUPS_ALLOWED` mengatur pendaftaran mandiri; akun pertama paling mudah dibuat dengan flag ini aktif.
- Panel admin butuh `VAULTWARDEN_ADMIN_TOKEN` (kosong = nonaktif).
- Hanya HTTP secara default: pakai untuk secret dev, bukan kredensial produksi.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
