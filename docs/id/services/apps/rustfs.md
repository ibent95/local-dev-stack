# RustFS (S3 storage)

**Profile** `rustfs` · **toggle** `LDS_ENABLE_RUSTFS` · **image** `rustfs/rustfs:latest`

Object storage kompatibel S3 — pengganti lokal AWS S3 untuk project Anda (upload, backup, file Parquet).

| | |
| --- | --- |
| **Dari host** | API `localhost:4508` · console `localhost:4509` |
| **Dari `lds-network`** | `rustfs:9000` (console `:9001`) |
| **UI web** | `rustfs.test` / `localhost:4509` (console) |

## Mulai cepat

```bash
AWS_ENDPOINT_URL=http://rustfs:9000
AWS_ACCESS_KEY_ID=<RUSTFS_ACCESS_KEY>
AWS_SECRET_ACCESS_KEY=<RUSTFS_SECRET_KEY>
AWS_REGION=us-east-1
AWS_S3_FORCE_PATH_STYLE=true
```

## Data & reset

Named volume `rustfs-data`.

Reset: `./lds.sh down rustfs -v`

## Catatan

- Sebagian besar SDK butuh path-style di endpoint lokal, kalau tidak ia mencoba `bucket.localhost`.
- Console (UI web) di `:9001`; S3 API tetap di `:9000`.
- Ia juga me-mount `data/duckdb`, jadi Trino/DuckDB bisa membaca file yang sama.

- Console dilayani di `rustfs.test` / `localhost:4509` di atas data yang sama dengan S3 API (`:4508`).
- Bucket default `RUSTFS_BUCKET` (default `lds-data`); bucket `uploads` milik Plane dibuat bersamanya saat boot pertama.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
