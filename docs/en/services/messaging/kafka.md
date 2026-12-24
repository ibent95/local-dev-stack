# Apache Kafka

**Profile** `kafka` · **toggle** `LDS_ENABLE_KAFKA` · **image** `dhi.io/kafka:4.3-debian13`

KRaft Kafka 4.3 (controller + broker, no ZooKeeper) with the whole CDC loop: two Connect workers and an Apicurio schema registry.

| | |
| --- | --- |
| **From the host** | `localhost:4420` (UI `:4424`) |
| **From `lds-network`** | `kafka-broker:9092` |
| **Web UI** | `kafka.test` / `localhost:4424` |

## Quick start

```bash
KAFKA_BROKERS=kafka-broker:9092        # from a container
# host clients use the EXTERNAL listener, published on host port 4420

kafka-console-producer.sh --bootstrap-server localhost:4420 --topic demo
```

## Data & reset

Named volumes `kafka-broker-data`, `kafka-controller-data`; node configs mounted from `configs/kafka/`.

Reset: `./lds.sh down kafka -v`

## Notes

- Two listeners on purpose: `9092` (INTERNAL) inside `lds-network`, `29092` (EXTERNAL) published on host port `4420`. Use the one that matches where your code runs.
- `KAFKA_TOPICS` is provisioned automatically by `up` (comma-separated `name[:partitions[:replication]]`).
- Connect: `connect-debezium:8083` (Debezium image) and `connect-generic:8083` (DHI kafka image). Schema registry: `schema-registry:8080`.
- `KAFKA_CLUSTER_ID` must be set before the first start; changing it later means wiping the `kafka-*-data` volumes. Full guide: [`09 · Kafka + Debezium`](../../09-kafka-debezium.md).

- Schema registry is **Apicurio in-memory** (`schema-registry:8080`): REST at `/apis/registry/v2`, Confluent-compatible at `/apis/ccompat/v7`; schemas reset on restart and are re-registered by the converters.
- `connect-debezium:8083` bundles the MySQL + Postgres connectors (connector JSON in `configs/kafka/connect/`); `connect-generic:8083` has **no** plugins — drop JARs in `configs/kafka/connect-generic/plugins/`.
- `kafka-ui` is kafbat, pre-wired to the broker, the registry and both Connect workers.
- The host listener's advertised address is hard-coded in `configs/kafka/broker.properties` (`EXTERNAL://localhost:4410`) and cannot read `KAFKA_HOST_PORT` — keep the two in sync or host clients are sent to the wrong port.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
