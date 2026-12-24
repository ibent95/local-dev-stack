# DBX (database client)

**Profile** `dbx` · **toggle** `LDS_ENABLE_DBX` · **image** `t8y2/dbx:0.6.77`

Client database web untuk 100+ engine (SQL, MongoDB, Redis, Cassandra, LDAP, Kafka…). Berjalan tanpa prompt password (`DBX_DISABLE_PASSWORD=1`) supaya UI langsung terbuka.

| | |
| --- | --- |
| **Dari host** | `localhost:4501` |
| **Dari `lds-network`** | `dbx:4224` |
| **UI web** | `db.test` / `localhost:4501` |

## Mulai cepat

```bash
# buka
start http://localhost:4501

# koneksi stack di-seed oleh
./lds.sh dbx-seed
```

## Data & reset

Bind-mount `data/dbx/`.

Reset: `rm -rf data/dbx`

## Catatan

- Sudah di-seed: MySQL, MariaDB, Postgres, MongoDB, SQL Server, Oracle, Valkey, plus seed per-nama untuk LLDAP, OpenLDAP, Kafka, RabbitMQ, dan Cassandra.
- Agent driver (RabbitMQ `mq`, Cassandra) dan plugin JDBC/LDAP/Kafka Studio dipasang sesuai kebutuhan oleh `dbx-seed` — kegagalan dicoba ulang pada `lds up dbx` berikutnya.
- Koneksi tersimpan di `data/dbx/dbx.db` dengan key di `data/dbx/.dbx/secret.key`.
- Di dalam network pakai nama service (`postgres:5432`); `localhost` pada koneksi tersimpan hanya jalan kalau DBX ada di host.

- Untuk mengunci UI lagi: `DBX_DISABLE_PASSWORD=0` plus `DBX_PASSWORD=…` di `.env`, lalu `./lds.sh up dbx`.
- Backup `data/dbx/dbx.db` **dan** `data/dbx/.dbx/secret.key` sebagai pasangan — koneksi tidak terbaca tanpa key itu.
- `DBX_MEM_LIMIT` (default `768m`); image di-pin lewat `DBX_VERSION`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
