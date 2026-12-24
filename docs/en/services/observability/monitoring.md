# Monitoring (Prometheus · Grafana · Loki · Tempo)

**Profile** `monitoring` · **toggle** `LDS_ENABLE_MONITORING` · **image** `prom/prometheus:v3.13.4`

One profile starts the whole loop: metrics (Prometheus + cAdvisor + node-exporter), logs (Alloy → Loki) and traces (OTel collector → Tempo). Grafana has all three datasources provisioned.

| | |
| --- | --- |
| **From the host** | Grafana `:4532` · Prometheus `:4533` · cAdvisor `:4534` · Loki `:4547` · Tempo `:4548` · OTLP `:4317`/`:4318` |
| **From `lds-network`** | `grafana:3000` · `prometheus:9090` · `loki:3100` · `tempo:3200` · `otel-collector:4318` |
| **Web UI** | `grafana.test` / `localhost:4532` |

## Quick start

```bash
# logs: nothing to configure — log to stdout/stderr and query
{container="myapp"}

# metrics: add a scrape job in configs/prometheus/prometheus.yml
  - job_name: myapp
    static_configs:
      - targets: ["myapp:3000"]

# traces + metrics push, from a container
OTEL_EXPORTER_OTLP_ENDPOINT=http://otel-collector:4318
OTEL_SERVICE_NAME=myapp
```

## Data & reset

Named volumes `prometheus-data`, `grafana-data`, `loki-data`, `alloy-data`; configs bind-mounted from `configs/{prometheus,grafana,loki,alloy,otel}/`.

Reset: `./lds.sh down monitoring -v`

## Notes

- Alloy tails every container through the Docker socket and labels lines with `container`, `stream` and `compose_project` — any `docker compose up` appears in Grafana within seconds.
- The Prometheus config is bind-mounted; apply changes with `./lds.sh restart monitoring`. A dead target only shows as DOWN, it never breaks Prometheus.
- Grafana is anonymous Admin by default (`GRAFANA_ANONYMOUS=false` restores `admin` / `GRAFANA_ADMIN_PASSWORD`).
- Loki and Tempo are headless: `loki.test/` and `tempo.test/` redirect to Grafana Explore with the right datasource selected.
- cAdvisor already gives per-container CPU/memory/network, even for apps with no instrumentation.

- Retention: Prometheus **15 days**, Loki **7 days**, Tempo **24 hours**.
- Prometheus also accepts **remote-write**, so the OTel collector can push metrics alongside the scraped ones.
- Grafana provisions **Prometheus, Loki and Tempo** on boot (no "add datasource" step), and trace ids in log lines link to the trace and back.
- The collector fans out one endpoint: traces → Tempo, logs → Loki, metrics → Prometheus remote-write.
- Loki, Tempo and the collector are distroless (no shell), so they have no in-container healthcheck — Prometheus scrapes them and a dead datasource is obvious in Grafana.
- Versions are pinned in `.env`: `LOKI_VERSION`, `TEMPO_VERSION`, `ALLOY_VERSION`, `CADVISOR_VERSION`, `NODE_EXPORTER_VERSION`, `OTEL_COLLECTOR_VERSION`.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
