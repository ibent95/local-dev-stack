# RabbitMQ

**Profile** `rabbitmq` · **toggle** `LDS_ENABLE_RABBITMQ` · **image** `rabbitmq:3.13.6-management-alpine`

RabbitMQ 3.13 with the management UI — AMQP queues for workers, plus the broker Plane uses for its Celery workers.

| | |
| --- | --- |
| **From the host** | `localhost:4410` (mgmt `:4411`) |
| **From `lds-network`** | `rabbitmq:5672` |
| **Web UI** | `localhost:4411` |

## Quick start

```bash
AMQP_URL=amqp://app:app@rabbitmq:5672/

# management UI: http://localhost:4411 (log in with RABBITMQ_USER / RABBITMQ_PASSWORD)
```

## Data & reset

Named volume `rabbitmq_data`.

Reset: `./lds.sh down rabbitmq -v`

## Notes

- Credentials: `RABBITMQ_USER` / `RABBITMQ_PASSWORD` / `RABBITMQ_VHOST`.
- DBX lists it as `RabbitMQ (LDS)`; the `mq` agent driver is installed by `dbx-seed`.
- Plane uses this broker, so queues are shared — use distinct queue names or a vhost per app.

- User, password and vhost (`RABBITMQ_USER` / `RABBITMQ_PASSWORD` / `RABBITMQ_VHOST`, default `app`/`app`/`app`) are created on the **first** boot of the `rabbitmq_data` volume; changing them later needs a volume reset (`./lds.sh down rabbitmq -v`).
- Queues are shared with Plane, so use distinct queue names or a vhost per app.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
