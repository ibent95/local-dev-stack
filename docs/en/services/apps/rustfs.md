# RustFS (S3 storage)

**Profile** `rustfs` · **toggle** `LDS_ENABLE_RUSTFS` · **image** `rustfs/rustfs:latest`

S3-compatible object storage — a local drop-in for AWS S3 in your project (uploads, backups, Parquet files).

| | |
| --- | --- |
| **From the host** | API `localhost:4508` · console `localhost:4509` |
| **From `lds-network`** | `rustfs:9000` (console `:9001`) |
| **Web UI** | `rustfs.test` / `localhost:4509` (console) |

## Quick start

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

## Notes

- Most SDKs need path-style addressing on a local endpoint, otherwise they try `bucket.localhost`.
- The console (web UI) is on `:9001`; the S3 API stays on `:9000`.
- It also mounts `data/duckdb`, so Trino/DuckDB can read the same files.

- The console is served at `rustfs.test` / `localhost:4509` over the same data the S3 API (`:4508`) exposes.
- The default bucket is `RUSTFS_BUCKET` (default `lds-data`); Plane's `uploads` bucket is created alongside it on first boot.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
