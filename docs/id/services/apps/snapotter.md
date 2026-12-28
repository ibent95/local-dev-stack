# SnapOtter (file conversion)

**Profile** `snapotter` · **toggle** `LDS_ENABLE_SNAPOTTER` · **image** `snapotter/snapotter:2.2.0`

Platform pengolah file: 300+ tool konversi/kompresi/OCR untuk gambar, video, audio, PDF, dan dokumen, termasuk model AI lokal.

| | |
| --- | --- |
| **Dari host** | `localhost:4538` |
| **Dari `lds-network`** | `snapotter:1349` |
| **UI web** | `snapotter.test` / `localhost:4538` |

## Mulai cepat

```bash
# buka (tanpa login kecuali SNAPOTTER_AUTH_ENABLED=true)
start http://snapotter.test

# dari dalam stack (mis. konversi dari app)
http://snapotter:1349
```

## Data & reset

Bind-mount `data/snapotter/`; metadata di Postgres (`lds_snapotter`).

Reset: `./lds.sh down snapotter -v`

## Catatan

- Berbagi Postgres (`lds_snapotter`) dan Redis logical DB 7 (BullMQ) untuk antrean job.
- File dan model AI di `data/snapotter/`; batas upload lewat `SNAPOTTER_MAX_UPLOAD_SIZE_MB`.
- Telemetri mati (`SNAPOTTER_TELEMETRY=0`), jadi tidak ada egress PostHog/Sentry.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
