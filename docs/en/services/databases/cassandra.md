# Apache Cassandra

**Profile** `cassandra` · **toggle** `LDS_ENABLE_CASSANDRA` · **image** `cassandra:5.0.9`

Apache Cassandra 5.0 — wide-column store for CQL. No DHI image exists, so it runs the upstream Apache image (Apache-2.0).

| | |
| --- | --- |
| **From the host** | `localhost:4413` |
| **From `lds-network`** | `cassandra:9042` |
| **Web UI** | — |

## Quick start

```bash
# CQL only — one node, keyspace per app
cqlsh cassandra 9042
cqlsh 127.0.0.1 4413

# from a driver
CASSANDRA_CONTACT_POINTS=cassandra:9042
```

## Data & reset

Named volume `cassandra-data`.

Reset: `./lds.sh down cassandra -v`

## Notes

- The image has no authenticator: any username/password is accepted, so the DBX seed uses `cassandra` with an empty password.
- Only CQL `9042` is published (host `4413`); internode `7000`/`7001` and JMX `7199` stay internal.
- `MAX_HEAP_SIZE=512M` / `HEAP_NEWSIZE=100M` are mandatory — `cassandra-env.sh` sizes the JVM from the host RAM, not the container limit. First boot formats the volume (~60–120 s).

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
