# PostgreSQL

**Profile** `postgres` · **toggle** `LDS_ENABLE_POSTGRES` · **image** `dhi.io/postgres:18.4-alpine3.24`

PostgreSQL 18.4 — database relasional bersama. Selain database `app` milik Anda, ia menyimpan metadata sebagian besar stack (`lds_superset`, `lds_metabase`, `lds_sonarqube`, `lds_keycloak`, `lds_plane`, …) yang dibuat dari `POSTGRES_INIT_SPECS`.

| | |
| --- | --- |
| **Dari host** | `localhost:4401` |
| **Dari `lds-network`** | `postgres:5432` |
| **UI web** | — |

## Mulai cepat

```bash
postgres://app:app@postgres:5432/app

# dari host
psql -h 127.0.0.1 -p 4401 -U app app
```

## Data & reset

Named volume `postgres-data` (plus skrip init dari `configs/postgres/init/`).

Reset: `./lds.sh down postgres -v`

## Catatan

- Buat database sendiri saat pertama dipakai dengan `CREATE DATABASE myapp;`, atau taruh file `.sql` di `configs/postgres/init/` (hanya jalan di volume kosong).
- Logical WAL aktif, jadi Debezium bisa membaca perubahannya.
- Kredensial: `POSTGRES_USER` / `POSTGRES_PASSWORD` / `POSTGRES_DB`; database tambahan berasal dari daftar `POSTGRES_INIT_SPECS`.

- Setelan WAL: `wal_level=logical`, `max_wal_senders=10`, `max_replication_slots=10` — syarat replikasi logis Debezium.
- Boot pertama menjalankan setiap `.sql` di `configs/postgres/init/` (hanya volume kosong).

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
