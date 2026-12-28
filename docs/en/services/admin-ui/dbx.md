# DBX (database client)

**Profile** `dbx` · **toggle** `LDS_ENABLE_DBX` · **image** `t8y2/dbx:0.6.77`

Web database client for 100+ engines (SQL, MongoDB, Redis, Cassandra, LDAP, Kafka…). Runs with the password prompt disabled (`DBX_DISABLE_PASSWORD=1`) so the UI opens straight away.

| | |
| --- | --- |
| **From the host** | `localhost:4501` |
| **From `lds-network`** | `dbx:4224` |
| **Web UI** | `db.test` / `localhost:4501` |

## Quick start

```bash
# open it
start http://localhost:4501

# the stack connections are seeded by
./lds.sh dbx-seed
```

## Data & reset

Bind-mounted `data/dbx/`.

Reset: `rm -rf data/dbx`

## Notes

- Pre-seeded: MySQL, MariaDB, Postgres, MongoDB, SQL Server, Oracle, Valkey, plus per-name seeds for LLDAP, OpenLDAP, Kafka, RabbitMQ and Cassandra.
- Agent drivers (RabbitMQ `mq`, Cassandra) and the JDBC/LDAP/Kafka Studio plugins are installed on demand by `dbx-seed` — a failed install is retried on the next `lds up dbx`.
- Connections live in `data/dbx/dbx.db` with the key in `data/dbx/.dbx/secret.key`.
- Inside the network use service names (`postgres:5432`); `localhost` in a saved connection only works when DBX itself runs on the host.

- To gate the UI again: `DBX_DISABLE_PASSWORD=0` plus `DBX_PASSWORD=…` in `.env`, then `./lds.sh up dbx`.
- Back up `data/dbx/dbx.db` **and** `data/dbx/.dbx/secret.key` as a pair — the connections are unreadable without the key.
- `DBX_MEM_LIMIT` (default `768m`); the image is pinned by `DBX_VERSION`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
