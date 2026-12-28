# Instatic (visual CMS)

**Profile** `instatic` · **toggle** `LDS_ENABLE_INSTATIC` · **image** `ghcr.io/corebunch/instatic:0.0.14`

Website builder / CMS visual self-hosted: halaman drag-and-drop, publish, kelola konten — penyimpanan SQLite, tanpa layanan eksternal.

| | |
| --- | --- |
| **Dari host** | `localhost:4528` |
| **Dari `lds-network`** | `instatic:3001` |
| **UI web** | `instatic.test` / `localhost:4528` (admin `/admin`) |

## Mulai cepat

```bash
# buka situsnya, admin di /admin
start http://instatic.test/admin
```

## Data & reset

Bind-mount `data/instatic/`.

Reset: `rm -rf data/instatic`

## Catatan

- Database SQLite dan upload ada di `data/instatic/` (`data` + `uploads`).
- Software pra-1.0: pin `INSTATIC_VERSION` dan siap-siap ada breaking change antar rilis.
- `PUBLIC_ORIGIN` harus sama dengan URL yang dibuka (`http://instatic.test`) atau link/aset rusak.

- Untuk pindah dari SQLite ke Postgres: buat `lds_instatic` dulu (`./lds.sh db init postgres`), lalu set `INSTATIC_DATABASE_URL=postgres://app:app@postgres:5432/lds_instatic`.
- `INSTATIC_TRUSTED_PROXY_CIDRS=0.0.0.0/0` membuat Instatic memercayai edge proxy LDS (khusus dev).
- Kunjungan pertama membuat site dan akun owner; admin ada di `/admin`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
