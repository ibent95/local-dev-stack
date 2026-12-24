# SnapOtter (file conversion)

**Profile** `snapotter` · **toggle** `LDS_ENABLE_SNAPOTTER` · **image** `snapotter/snapotter:2.2.0`

File-processing platform: 300+ convert/compress/OCR tools over images, video, audio, PDF and documents, including local AI models.

| | |
| --- | --- |
| **From the host** | `localhost:4538` |
| **From `lds-network`** | `snapotter:1349` |
| **Web UI** | `snapotter.test` / `localhost:4538` |

## Quick start

```bash
# open it (no login unless SNAPOTTER_AUTH_ENABLED=true)
start http://snapotter.test

# within a stack (e.g. convert from your app)
http://snapotter:1349
```

## Data & reset

Bind-mounted `data/snapotter/`; metadata in Postgres (`lds_snapotter`).

Reset: `./lds.sh down snapotter -v`

## Notes

- Shares Postgres (`lds_snapotter`) and Redis logical DB 7 (BullMQ) for its job queue.
- Files and AI models live in `data/snapotter/`; upload limit via `SNAPOTTER_MAX_UPLOAD_SIZE_MB`.
- Telemetry is off (`SNAPOTTER_TELEMETRY=0`), so no PostHog/Sentry egress.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
