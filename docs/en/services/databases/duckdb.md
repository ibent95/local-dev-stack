# DuckDB

**Profile** `duckdb` · **toggle** `LDS_ENABLE_DUCKDB` · **image** `local/local-dev-stack/duckdb:latest`

DuckDB as an **embedded, file-based** analytical engine: there is no server and no network port. It reads Parquet/CSV/JSON files from the shared `duckdb-data` volume.

| | |
| --- | --- |
| **From the host** | no port — file engine |
| **From `lds-network`** | `duckdb` (container, CLI only) |
| **Web UI** | — |

## Quick start

```bash
# open a shell in the container
docker compose exec duckdb duckdb /data/data.duckdb

# or run one query
docker compose exec duckdb duckdb -c "SELECT 42;"
```

## Data & reset

Named volume `duckdb-data`.

Reset: `./lds.sh down duckdb -v`

## Notes

- Your app can also embed DuckDB as a library — the container is there for ad-hoc queries and for Trino to read the same files.
- Files live in the `duckdb-data` volume, which RustFS also mounts at `/data/duckdb`.

- The same `duckdb-data` volume is mounted at `/data` in DBX: add a DuckDB connection to `/data/data.duckdb` in **read-only** mode to browse it.
- Query files directly: `read_parquet('/data/sales.parquet')`, `read_csv('/data/x.csv')`.
- `./lds.sh seed-data` writes sample files into `data/duckdb/` (they appear at `/data/`).
- `DUCKDB_MEM_LIMIT` (default `256m`) caps the container.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
