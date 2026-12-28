# Soketi (Pusher)

**Profile** `soketi` · **toggle** `LDS_ENABLE_SOKETI` · **image** `quay.io/soketi/soketi:1.6-16-alpine`

Soketi berbicara **protokol Pusher** — pengganti langsung untuk client Laravel Echo/Reverb atau `pusher-js` tanpa akun Pusher.

| | |
| --- | --- |
| **Dari host** | `ws://localhost:4440` |
| **Dari `lds-network`** | `soketi:6001` |
| **UI web** | — |

## Mulai cepat

```bash
PUSHER_APP_ID=<SOKETI_APP_ID>
PUSHER_KEY=<SOKETI_APP_KEY>
PUSHER_SECRET=<SOKETI_APP_SECRET>
PUSHER_HOST=soketi          # dari container; localhost dari host
PUSHER_PORT=6001
PUSHER_USE_TLS=false
```

## Data & reset

Tanpa volume — stateless.

Reset: `./lds.sh restart soketi`

## Catatan

- Stateless: tanpa volume, tidak ada yang perlu di-reset — presence/channel hanya hidup selama client terhubung.
- Tidak bisa ditukar dengan Centrifugo atau MQTT: masing-masing memakai protokol client berbeda.
- Kredensial app adalah variabel `SOKETI_APP_*` di `.env`.

- Juga dilayani sebagai `ws.test` (`SOKETI_HOST`) lewat proxy; batas `SOKETI_MEM_LIMIT` (default `256m`) dan `SOKETI_CPUS` (`0.50`).
- Kredensial dev: `SOKETI_APP_ID` / `SOKETI_APP_KEY` / `SOKETI_APP_SECRET` — override sebelum dibagikan.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
