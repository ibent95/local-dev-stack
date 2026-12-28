# MongoDB

**Profile** `mongo` · **toggle** `LDS_ENABLE_MONGO` · **image** `dhi.io/mongodb:8.3-debian13-dev`

MongoDB 8.3 sebagai **replica set satu node** (`rs0`) dengan autentikasi — mode replica set dibutuhkan untuk change stream dan CDC Debezium.

| | |
| --- | --- |
| **Dari host** | `localhost:4402` |
| **Dari `lds-network`** | `mongo:27017` |
| **UI web** | — |

## Mulai cepat

```bash
mongodb://app:app@mongo:27017/app?authSource=app

# user root, database admin
mongodb://admin:<MONGO_ROOT_PASSWORD>@mongo:27017/?authSource=admin
```

## Data & reset

Named volume `mongo-data` (data) dan `mongo-config` (keyfile).

Reset: `./lds.sh down mongo -v`

## Catatan

- `mongo-init` menginisiasi `rs0` dan membuat kedua user (root di `admin`, user read/write di `MONGO_DATABASE`); idempoten dan otomatis jalan saat `up`.
- Autentikasi butuh keyfile internal yang dibuat di volume `mongo-config` saat boot pertama — jangan dihapus selama `mongo-data` masih ada.
- Memakai flavour `-dev`: `mongosh` dan shell diperlukan untuk keyfile + user + healthcheck.

- Replica set dan kedua user dibuat oleh `scripts/run/mongo-init.*` (otomatis, idempoten) — bukan `MONGO_INITDB_*`, yang tidak bisa membuat user di server replica set.
- `*.js` / `*.sh` di `configs/mongo/init/` dijalankan pada boot pertama.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
