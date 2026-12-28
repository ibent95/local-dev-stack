# Metabase

**Profile** `metabase` · **toggle** `LDS_ENABLE_METABASE` · **image** `metabase/metabase:v0.63.19.x`

Alternatif BI yang lebih sederhana dari Superset: pertanyaan klik-klik tanpa SQL, dashboard untuk pengguna non-teknis.

| | |
| --- | --- |
| **Dari host** | `localhost:4541` |
| **Dari `lds-network`** | `metabase:3000` |
| **UI web** | `metabase.test` / `localhost:4541` |

## Mulai cepat

```bash
# buka — kunjungan pertama menjalankan wizard setup (tanpa login default)
start http://metabase.test
```

## Data & reset

Metadata di Postgres (`lds_metabase`); `data/metabase/` menyimpan file H2 lama.

Reset: `./lds.sh restart metabase`

## Catatan

- Database aplikasinya Postgres bersama (`lds_metabase`) yang dibuat dari `POSTGRES_INIT_SPECS`; `data/metabase/` hanya menyimpan file H2 lama.
- Dialog "add database" lebih toleran daripada Superset: host `postgres`, port `5432`, database `app`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
