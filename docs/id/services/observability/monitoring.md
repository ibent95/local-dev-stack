# Monitoring (Prometheus · Grafana · Loki · Tempo)

**Profile** `monitoring` · **toggle** `LDS_ENABLE_MONITORING` · **image** `prom/prometheus:v3.13.4`

Satu profile menyalakan seluruh rangkaian: metric (Prometheus + cAdvisor + node-exporter), log (Alloy → Loki), dan trace (OTel collector → Tempo). Grafana sudah punya ketiga datasource ter-provision.

| | |
| --- | --- |
| **Dari host** | Grafana `:4532` · Prometheus `:4533` · cAdvisor `:4534` · Loki `:4547` · Tempo `:4548` · OTLP `:4317`/`:4318` |
| **Dari `lds-network`** | `grafana:3000` · `prometheus:9090` · `loki:3100` · `tempo:3200` · `otel-collector:4318` |
| **UI web** | `grafana.test` / `localhost:4532` |

## Mulai cepat

```bash
# log: tanpa konfigurasi — tulis ke stdout/stderr lalu query
{container="myapp"}

# metric: tambah job scrape di configs/prometheus/prometheus.yml
  - job_name: myapp
    static_configs:
      - targets: ["myapp:3000"]

# trace + push metric, dari container
OTEL_EXPORTER_OTLP_ENDPOINT=http://otel-collector:4318
OTEL_SERVICE_NAME=myapp
```

## Data & reset

Named volume `prometheus-data`, `grafana-data`, `loki-data`, `alloy-data`; config dari `configs/{prometheus,grafana,loki,alloy,otel}/`.

Reset: `./lds.sh down monitoring -v`

## Catatan

- Alloy membaca semua container lewat Docker socket dan memberi label `container`, `stream`, `compose_project` — setiap `docker compose up` muncul di Grafana dalam hitungan detik.
- Config Prometheus di-bind-mount; terapkan perubahan dengan `./lds.sh restart monitoring`. Target mati hanya tampil DOWN, tidak merusak Prometheus.
- Grafana anonim Admin secara default (`GRAFANA_ANONYMOUS=false` mengembalikan `admin` / `GRAFANA_ADMIN_PASSWORD`).
- Loki dan Tempo headless: `loki.test/` dan `tempo.test/` mengarah ke Grafana Explore dengan datasource yang tepat.
- cAdvisor sudah memberi CPU/memori/network per container, bahkan untuk app tanpa instrumentasi.

- Retensi: Prometheus **15 hari**, Loki **7 hari**, Tempo **24 jam**.
- Prometheus juga menerima **remote-write**, jadi OTel collector bisa mendorong metrik di samping hasil scrape.
- Grafana menyiapkan **Prometheus, Loki dan Tempo** saat boot (tanpa langkah "add datasource"), dan trace id di baris log menautkan ke trace dan sebaliknya.
- Collector mem-fan-out satu endpoint: trace → Tempo, log → Loki, metrik → Prometheus remote-write.
- Loki, Tempo dan collector adalah image distroless (tanpa shell), jadi tidak punya healthcheck in-container — Prometheus yang scrape, dan datasource mati langsung terlihat di Grafana.
- Versi di-pin di `.env`: `LOKI_VERSION`, `TEMPO_VERSION`, `ALLOY_VERSION`, `CADVISOR_VERSION`, `NODE_EXPORTER_VERSION`, `OTEL_COLLECTOR_VERSION`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
