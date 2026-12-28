# Plane

**Profile** `plane` · **toggle** `LDS_ENABLE_PLANE` · **image** `makeplane/plane-frontend:stable`

Open-source project management (Jira/Linear alternative) — vendor CE stack of 13 containers: frontend, space, admin, live, api, celery worker/beat, migrator and a Caddy edge.

| | |
| --- | --- |
| **From the host** | `localhost:4543` |
| **From `lds-network`** | `plane-proxy:80` |
| **Web UI** | `plane.test` / `localhost:4543` |

## Quick start

```bash
# first visit runs the setup wizard
start http://plane.test
```

## Data & reset

State in Postgres/Redis/RabbitMQ/RustFS; Plane logs in named volumes.

Reset: `./lds.sh down plane -v`

## Notes

- Shared infrastructure: Postgres `lds_plane`, Redis DB 0, RabbitMQ, and RustFS bucket `uploads`.
- The edge container is named `plane-proxy` — that is Plane's Caddy, not the LDS `proxy`.
- The migrator runs on every `up`; the exited container is cleaned up by the `up` hooks. First boot takes a few minutes.

- Set `PLANE_SECRET_KEY` and `PLANE_LIVE_SECRET_KEY` in `.env` before sharing the instance.
- A failed migration keeps the one-shot container for `docker logs lds-plane-migrator`; after a successful `up` it is removed automatically.
- Plane's own volumes are `local-dev-stack_{logs_*,proxy_*}` — `./lds.sh down plane -v` wipes them together with the data.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
