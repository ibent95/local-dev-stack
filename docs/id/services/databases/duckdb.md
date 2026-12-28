# DuckDB

**Profile** `duckdb` · **toggle** `LDS_ENABLE_DUCKDB` · **image** `local/local-dev-stack/duckdb:latest`

DuckDB sebagai engine analitik **tertanam berbasis file**: tanpa server dan tanpa port network. Ia membaca Parquet/CSV/JSON dari volume bersama `duckdb-data`.

| | |
| --- | --- |
| **Dari host** | no port — file engine |
| **Dari `lds-network`** | `duckdb` (container, CLI only) |
| **UI web** | — |

## Mulai cepat

```bash
# buka shell di container
docker compose exec duckdb duckdb /data/data.duckdb

# atau jalankan satu query
docker compose exec duckdb duckdb -c "SELECT 42;"
```

## Data & reset

Named volume `duckdb-data`.

Reset: `./lds.sh down duckdb -v`

## Catatan

- App Anda juga bisa memakai DuckDB sebagai library — container ini untuk query ad-hoc dan untuk dibaca Trino dari file yang sama.
- File berada di volume `duckdb-data`, yang juga di-mount RustFS di `/data/duckdb`.

- Volume `duckdb-data` yang sama di-mount di `/data` pada DBX: tambahkan koneksi DuckDB ke `/data/data.duckdb` mode **read-only** untuk menjelajahinya.
- Query file langsung: `read_parquet('/data/sales.parquet')`, `read_csv('/data/x.csv')`.
- `./lds.sh seed-data` menulis file contoh ke `data/duckdb/` (muncul di `/data/`).
- `DUCKDB_MEM_LIMIT` (default `256m`) membatasi container.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
