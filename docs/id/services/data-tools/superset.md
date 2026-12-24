# Apache Superset

**Profile** `superset` · **toggle** `LDS_ENABLE_SUPERSET` · **image** `dhi.io/superset:6.1-debian13`

Platform BI untuk dashboard dan eksplorasi SQL. Metadata di Postgres bersama (`lds_superset`); login pertama `admin` / `admin`.

| | |
| --- | --- |
| **Dari host** | `localhost:4504` |
| **Dari `lds-network`** | `superset:8088` |
| **UI web** | `superset.test` / `localhost:4504` |

## Mulai cepat

```bash
# buka dan login: admin / admin
start http://superset.test

# tambah database: Settings -> Database Connections
# URI SQLAlchemy, dari dalam network:
postgresql://app:app@postgres:5432/app
```

## Data & reset

Metadata di Postgres (`lds_superset`); bind-mount `data/superset/` untuk config dan cache.

Reset: `./lds.sh restart superset`

## Catatan

- Inisialisasi sendiri saat boot pertama di dalam venv (start pertama lambat); tidak ada langkah `superset init` terpisah.
- Pakai URI internal untuk dataset: `postgres:5432`, `mysql:3306`, `trino:8080`.
- Config/cache/project: `data/superset/`; database metadata tetap ada walau `lds down superset`.


## Menghubungkan Superset ke Trino

1. `./lds.sh up superset trino`
2. **Settings → Database Connections → + Database**, driver **Trino**
3. SQLAlchemy URI `trino://trino:8080/hive/default` (dari host: `trino://localhost:4451/hive/default`)
4. **Test Connection** → **Save**

Driver Python Trino dipasang saat Superset start ke `/app/pythonpath` yang writable (venv milik root), jadi tidak perlu `pip install` manual.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
