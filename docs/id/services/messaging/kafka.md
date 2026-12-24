# Apache Kafka

**Profile** `kafka` · **toggle** `LDS_ENABLE_KAFKA` · **image** `dhi.io/kafka:4.3-debian13`

Kafka 4.3 KRaft (controller + broker, tanpa ZooKeeper) dengan seluruh rangkaian CDC: dua Connect worker dan Apicurio schema registry.

| | |
| --- | --- |
| **Dari host** | `localhost:4420` (UI `:4424`) |
| **Dari `lds-network`** | `kafka-broker:9092` |
| **UI web** | `kafka.test` / `localhost:4424` |

## Mulai cepat

```bash
KAFKA_BROKERS=kafka-broker:9092        # dari container
# client host memakai listener EXTERNAL, dipublikasikan di port host 4420

kafka-console-producer.sh --bootstrap-server localhost:4420 --topic demo
```

## Data & reset

Named volume `kafka-broker-data`, `kafka-controller-data`; config node dari `configs/kafka/`.

Reset: `./lds.sh down kafka -v`

## Catatan

- Dua listener memang disengaja: `9092` (INTERNAL) di dalam `lds-network`, `29092` (EXTERNAL) dipublikasikan di port host `4420`. Pakai yang sesuai tempat kode Anda jalan.
- `KAFKA_TOPICS` disiapkan otomatis oleh `up` (dipisah koma: `nama[:partisi[:replikasi]]`).
- Connect: `connect-debezium:8083` (image Debezium) dan `connect-generic:8083` (image kafka DHI). Schema registry: `schema-registry:8080`.
- `KAFKA_CLUSTER_ID` wajib diset sebelum start pertama; mengubahnya nanti berarti menghapus volume `kafka-*-data`. Panduan lengkap: [`09 · Kafka + Debezium`](../../09-kafka-debezium.md).

- Schema registry adalah **Apicurio in-memory** (`schema-registry:8080`): REST di `/apis/registry/v2`, kompatibel Confluent di `/apis/ccompat/v7`; schema hilang saat restart dan didaftarkan ulang otomatis oleh converter.
- `connect-debezium:8083` membawa connector MySQL + Postgres (JSON connector di `configs/kafka/connect/`); `connect-generic:8083` **tanpa** plugin — taruh JAR di `configs/kafka/connect-generic/plugins/`.
- `kafka-ui` adalah kafbat, sudah terhubung ke broker, registry dan kedua worker Connect.
- Alamat advertised listener host di-hard-code di `configs/kafka/broker.properties` (`EXTERNAL://localhost:4410`) dan tidak bisa membaca `KAFKA_HOST_PORT` — samakan keduanya atau client host diarahkan ke port yang salah.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
