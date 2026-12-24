# Centrifugo

**Profile** `centrifugo` · **toggle** `LDS_ENABLE_CENTRIFUGO` · **image** `centrifugo/centrifugo:v5`

Centrifugo v5 — channel WebSocket mentah dengan UI admin, untuk SDK JS Centrifuge. Berjalan dalam mode dev `--*_insecure`.

| | |
| --- | --- |
| **Dari host** | `http://localhost:4441` |
| **Dari `lds-network`** | `centrifugo:8000` |
| **UI web** | `centrifugo.test` (admin UI) |

## Mulai cepat

```bash
CENTRIFUGO_URL=http://centrifugo:8000
CENTRIFUGO_API_KEY=<CENTRIFUGO_API_KEY>
CENTRIFUGO_TOKEN_HMAC_SECRET_KEY=<CENTRIFUGO_TOKEN_HMAC_SECRET_KEY>
```

## Data & reset

Tanpa volume — stateless.

Reset: `./lds.sh restart centrifugo`

## Catatan

- Client terhubung lewat WebSocket; server mem-publish lewat HTTP API (atau SDK server) dengan API key.
- Login UI admin: `CENTRIFUGO_ADMIN_PASSWORD`; membuka dari origin selain yang di-pin kena masalah cookie/iframe yang sama seperti Keycloak.
- Stateless — tanpa volume.

- Mode dev memakai `--admin_insecure --client_insecure --api_insecure`, jadi tidak perlu JWT; matikan flag itu untuk mewajibkan auth.
- Batas: `CENTRIFUGO_MEM_LIMIT` (default `256m`), `CENTRIFUGO_CPUS` (default `0.50`).

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
