# Hoppscotch

**Profile** `hoppscotch` · **toggle** `LDS_ENABLE_HOPPSCOTCH` · **image** `hoppscotch/hoppscotch:2026.9.0`

Self-hosted API client (Postman alternative) — REST, GraphQL, WebSocket, SSE, with collections and environments shared by the team.

| | |
| --- | --- |
| **From the host** | `localhost:4542` |
| **From `lds-network`** | `hoppscotch:80` |
| **Web UI** | `hoppscotch.test` / `localhost:4542` |

## Quick start

```bash
# open the app
start http://hoppscotch.test
# admin/onboarding
start http://hoppscotch.test/admin
```

## Data & reset

Metadata in Postgres (`lds_hoppscotch`).

Reset: `./lds.sh restart hoppscotch`

## Notes

- One AIO container in subpath mode: app `/`, admin `/admin`, backend `/backend`.
- Its database is `lds_hoppscotch` in the shared Postgres; Prisma migrations run in the `hoppscotch-migrate` one-shot on every `up`.
- Email magic links land in Mailpit (`mail` profile). OAuth client IDs are configured in `/admin` onboarding.

- `HOPPSCOTCH_BASE_URL` defaults to `https://` because the edge proxy can terminate TLS; with `LDS_ENABLE_HTTPS=false` set it (and `HOPPSCOTCH_WS_URL`) to `http://` / `ws://`, or login and magic links point at a scheme that is not listening.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
