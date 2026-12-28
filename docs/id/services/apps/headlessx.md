# HeadlessX (browser automation)

**Profile** `headlessx` · **toggle** `LDS_ENABLE_HEADLESSX` · **image** `local/local-dev-stack/headlessx-api:latest`

Platform otomasi browser anti-deteksi (scraping, screenshot, PDF, metadata YouTube) dengan REST API dan endpoint MCP untuk tool AI.

| | |
| --- | --- |
| **Dari host** | web `:4515` · API `:4516` · sidecars `:4517`/`:4519` |
| **Dari `lds-network`** | `headlessx-api:8000` · `headlessx-web:3000` |
| **UI web** | `headlessx.test` / `localhost:4515` |

## Mulai cepat

```bash
# UI web
start http://headlessx.test

# API dari container
http://headlessx-api:8000
```

## Data & reset

Named volume `headlessx-browser-profile`, `headlessx-models`, `headlessx-yt-engine-tmp`; source di `data/headlessx`.

Reset: `./lds.sh down headlessx -v`

## Catatan

- Dibangun dari source di `data/headlessx` (bind-mount), jadi start pertama melakukan kompilasi.
- Memakai Postgres dan Redis bersama; profil browser dan model ada di named volume.
- Sidecar: `headlessx-html-to-md` (4517) dan `headlessx-yt-engine` (4519).

- Setiap route API kecuali health butuh `x-api-key`: buat key di halaman **API Keys** dashboard (jangan pakai ulang key internal dashboard untuk MCP).
- Secret: `HEADLESSX_DASHBOARD_INTERNAL_API_KEY` dan `HEADLESSX_CREDENTIAL_ENCRYPTION_KEY` hanya default dev — override.
- Queue memakai Redis logical DB `HEADLESSX_REDIS_DB` (default `4`).
- Google AI Search: playground → **Build Cookies** → browsing sekali → **Stop Browser**; sesi tersimpan di volume `headlessx-browser-profile`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
