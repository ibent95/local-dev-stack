# Trino

**Profile** `trino` · **toggle** `LDS_ENABLE_TRINO` · **image** `trinodb/trino:latest`

Trino — a distributed SQL query engine over other systems. The profile also brings a Hive metastore so Trino can query the object store, plus DuckDB files.

| | |
| --- | --- |
| **From the host** | `localhost:4451` |
| **From `lds-network`** | `trino:8080` |
| **Web UI** | — |

## Quick start

```bash
# JDBC / any Trino client
trino://trino:8080
# from the host
trino://localhost:4451

# CLI
 docker compose exec trino trino --execute 'SHOW CATALOGS;'
```

## Data & reset

Hive metastore metadata lives outside the container; query data in `data/trino` and `duckdb-data`.

Reset: `./lds.sh down trino -v`

## Notes

- Good for federated analytics: one SQL statement across Postgres, the Hive/object-store data and files, without copying data.
- The web UI (query editor + history) is served on the same port.
- Its driver ships in `assets/jdbc/trino-jdbc-483.jar`, so Hop can use Trino as a source.


## Connect Superset to Trino

1. `./lds.sh up superset trino`
2. **Settings → Database Connections → + Database** → **Trino**
3. SQLAlchemy URI `trino://trino:8080/hive/default` (host: `trino://localhost:4451/hive/default`)
4. **Test Connection** → **Save**

The Trino driver is installed into Superset's `/app/pythonpath` at startup.

## Connect Apache Hop to Trino

1. Fetch the driver once:

   ```bash
   curl -fsSL -o assets/jdbc/trino-jdbc-483.jar \
     https://repo1.maven.org/maven2/io/trino/trino-jdbc/483/trino-jdbc-483.jar
   ```
2. `./lds.sh up hop trino`, then open `http://hop.test/ui`
3. **Metadata → Relational Database Connections → New**: type **Generic**, access **Native (JDBC)**
4. Driver class `io.trino.jdbc.TrinoDriver`, URL `jdbc:trino://trino:8080/hive/default`
5. **Test** → **Save**

## Query recipes

```sql
-- built-in sample data, no setup
SELECT * FROM tpch.tiny.orders LIMIT 10;

-- register Parquet files through the Hive metastore
CREATE TABLE hive.parquet_schema.sales (
  date DATE, product VARCHAR, revenue DOUBLE
) WITH (format = 'PARQUET', external_location = 'local:///data/trino/sales/');

-- federate: Trino + MySQL in one statement
SELECT * FROM tpch.tiny.orders o
JOIN mysql.mysql_app.users u ON o.custkey = u.id;
```

The web UI is `http://localhost:4451/ui` (query editor, history, cluster view). `TRINO_MEM_LIMIT` defaults to `2g`; the metastore is `hive-metastore` (Apache Hive image) backed by `lds_hive_metastore` on the shared Postgres.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
