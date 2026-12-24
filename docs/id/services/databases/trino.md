# Trino

**Profile** `trino` · **toggle** `LDS_ENABLE_TRINO` · **image** `trinodb/trino:latest`

Trino — engine query SQL terdistribusi di atas sistem lain. Profile-nya juga membawa Hive metastore agar Trino bisa membaca object store, plus file DuckDB.

| | |
| --- | --- |
| **Dari host** | `localhost:4451` |
| **Dari `lds-network`** | `trino:8080` |
| **UI web** | — |

## Mulai cepat

```bash
# JDBC / client Trino apa pun
trino://trino:8080
# dari host
trino://localhost:4451

# CLI
 docker compose exec trino trino --execute 'SHOW CATALOGS;'
```

## Data & reset

Metadata Hive metastore di luar container; data query di `data/trino` dan `duckdb-data`.

Reset: `./lds.sh down trino -v`

## Catatan

- Cocok untuk analitik federatif: satu query SQL melintasi Postgres, data Hive/object store, dan file, tanpa menyalin data.
- Web UI (editor query + riwayat) memakai port yang sama.
- Driver-nya tersedia di `assets/jdbc/trino-jdbc-483.jar`, jadi Hop bisa memakai Trino sebagai sumber.


## Menghubungkan Superset ke Trino

1. `./lds.sh up superset trino`
2. **Settings → Database Connections → + Database** → **Trino**
3. SQLAlchemy URI `trino://trino:8080/hive/default` (host: `trino://localhost:4451/hive/default`)
4. **Test Connection** → **Save**

Driver Trino dipasang ke `/app/pythonpath` Superset saat startup.

## Menghubungkan Apache Hop ke Trino

1. Ambil driver sekali:

   ```bash
   curl -fsSL -o assets/jdbc/trino-jdbc-483.jar \
     https://repo1.maven.org/maven2/io/trino/trino-jdbc/483/trino-jdbc-483.jar
   ```
2. `./lds.sh up hop trino`, lalu buka `http://hop.test/ui`
3. **Metadata → Relational Database Connections → New**: tipe **Generic**, akses **Native (JDBC)**
4. Driver class `io.trino.jdbc.TrinoDriver`, URL `jdbc:trino://trino:8080/hive/default`
5. **Test** → **Save**

## Resep query

```sql
-- data contoh bawaan, tanpa setup
SELECT * FROM tpch.tiny.orders LIMIT 10;

-- daftarkan file Parquet lewat Hive metastore
CREATE TABLE hive.parquet_schema.sales (
  date DATE, product VARCHAR, revenue DOUBLE
) WITH (format = 'PARQUET', external_location = 'local:///data/trino/sales/');

-- federasi: Trino + MySQL dalam satu statement
SELECT * FROM tpch.tiny.orders o
JOIN mysql.mysql_app.users u ON o.custkey = u.id;
```

UI web di `http://localhost:4451/ui` (editor query, histori, ringkasan cluster). `TRINO_MEM_LIMIT` default `2g`; metastore adalah `hive-metastore` (image Apache Hive) dengan database `lds_hive_metastore` di Postgres bersama.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
