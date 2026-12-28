# MongoDB

**Profile** `mongo` · **toggle** `LDS_ENABLE_MONGO` · **image** `dhi.io/mongodb:8.3-debian13-dev`

MongoDB 8.3 as a **single-node replica set** (`rs0`) with authentication — replica-set mode is required for change streams and Debezium CDC.

| | |
| --- | --- |
| **From the host** | `localhost:4402` |
| **From `lds-network`** | `mongo:27017` |
| **Web UI** | — |

## Quick start

```bash
mongodb://app:app@mongo:27017/app?authSource=app

# root user, admin database
mongodb://admin:<MONGO_ROOT_PASSWORD>@mongo:27017/?authSource=admin
```

## Data & reset

Named volumes `mongo-data` (data) and `mongo-config` (keyfile).

Reset: `./lds.sh down mongo -v`

## Notes

- `mongo-init` initiates `rs0` and creates both users (root in `admin`, read/write app user in `MONGO_DATABASE`); it is idempotent and auto-runs on `up`.
- Authentication needs an internal keyfile, generated into the `mongo-config` volume on first boot — do not delete it while `mongo-data` survives.
- Use the `-dev` flavour: `mongosh` and a shell are needed for the keyfile + users + healthcheck.

- The replica set and both users are created by `scripts/run/mongo-init.*` (auto-run, idempotent) — not by `MONGO_INITDB_*`, which cannot create users on a replica-set server.
- `*.js` / `*.sh` in `configs/mongo/init/` run on the first boot.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
