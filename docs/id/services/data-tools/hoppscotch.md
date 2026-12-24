# Hoppscotch

**Profile** `hoppscotch` · **toggle** `LDS_ENABLE_HOPPSCOTCH` · **image** `hoppscotch/hoppscotch:2026.9.0`

Client API self-hosted (alternatif Postman) — REST, GraphQL, WebSocket, SSE, dengan collection dan environment yang dibagi tim.

| | |
| --- | --- |
| **Dari host** | `localhost:4542` |
| **Dari `lds-network`** | `hoppscotch:80` |
| **UI web** | `hoppscotch.test` / `localhost:4542` |

## Mulai cepat

```bash
# buka aplikasinya
start http://hoppscotch.test
# admin/onboarding
start http://hoppscotch.test/admin
```

## Data & reset

Metadata di Postgres (`lds_hoppscotch`).

Reset: `./lds.sh restart hoppscotch`

## Catatan

- Satu container AIO dalam mode subpath: app `/`, admin `/admin`, backend `/backend`.
- Database-nya `lds_hoppscotch` di Postgres bersama; migrasi Prisma dijalankan one-shot `hoppscotch-migrate` setiap `up`.
- Magic link email masuk ke Mailpit (profile `mail`). Client ID OAuth diatur di onboarding `/admin`.

- `HOPPSCOTCH_BASE_URL` default `https://` karena edge proxy bisa menerminasi TLS; dengan `LDS_ENABLE_HTTPS=false` ubah nilainya (dan `HOPPSCOTCH_WS_URL`) ke `http://` / `ws://`, kalau tidak login dan magic link mengarah ke skema yang tidak listen.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
