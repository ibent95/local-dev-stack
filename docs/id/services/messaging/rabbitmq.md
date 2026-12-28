# RabbitMQ

**Profile** `rabbitmq` · **toggle** `LDS_ENABLE_RABBITMQ` · **image** `rabbitmq:3.13.6-management-alpine`

RabbitMQ 3.13 dengan UI management — antrean AMQP untuk worker, sekaligus broker yang dipakai Plane untuk worker Celery-nya.

| | |
| --- | --- |
| **Dari host** | `localhost:4410` (mgmt `:4411`) |
| **Dari `lds-network`** | `rabbitmq:5672` |
| **UI web** | `localhost:4411` |

## Mulai cepat

```bash
AMQP_URL=amqp://app:app@rabbitmq:5672/

# UI management: http://localhost:4411 (login dengan RABBITMQ_USER / RABBITMQ_PASSWORD)
```

## Data & reset

Named volume `rabbitmq_data`.

Reset: `./lds.sh down rabbitmq -v`

## Catatan

- Kredensial: `RABBITMQ_USER` / `RABBITMQ_PASSWORD` / `RABBITMQ_VHOST`.
- DBX menampilkannya sebagai `RabbitMQ (LDS)`; agent driver `mq` dipasang oleh `dbx-seed`.
- Plane memakai broker ini, jadi antrean terbagi — gunakan nama queue berbeda atau vhost terpisah per app.

- User, password dan vhost (`RABBITMQ_USER` / `RABBITMQ_PASSWORD` / `RABBITMQ_VHOST`, default `app`/`app`/`app`) dibuat pada boot **pertama** volume `rabbitmq_data`; mengubahnya nanti butuh reset volume (`./lds.sh down rabbitmq -v`).
- Queue dipakai bersama Plane, jadi gunakan nama queue berbeda atau vhost per app.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
