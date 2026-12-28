# Apache Cassandra

**Profile** `cassandra` · **toggle** `LDS_ENABLE_CASSANDRA` · **image** `cassandra:5.0.9`

Apache Cassandra 5.0 — wide-column store dengan CQL. Tidak ada image DHI, jadi memakai image upstream Apache (Apache-2.0).

| | |
| --- | --- |
| **Dari host** | `localhost:4413` |
| **Dari `lds-network`** | `cassandra:9042` |
| **UI web** | — |

## Mulai cepat

```bash
# hanya CQL — satu node, keyspace per app
cqlsh cassandra 9042
cqlsh 127.0.0.1 4413

# dari driver
CASSANDRA_CONTACT_POINTS=cassandra:9042
```

## Data & reset

Named volume `cassandra-data`.

Reset: `./lds.sh down cassandra -v`

## Catatan

- Image tidak punya authenticator: user/password apa pun diterima, jadi seed DBX memakai `cassandra` dengan password kosong.
- Hanya CQL `9042` yang dipublish (host `4413`); internode `7000`/`7001` dan JMX `7199` tetap internal.
- `MAX_HEAP_SIZE=512M` / `HEAP_NEWSIZE=100M` wajib — `cassandra-env.sh` menghitung JVM dari RAM host, bukan limit container. Boot pertama memformat volume (~60–120 dtk).

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
