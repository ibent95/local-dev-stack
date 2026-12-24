# Oracle Database Free

**Profile** `oracle` · **toggle** `LDS_ENABLE_ORACLE` · **image** `gvenzl/oracle-free:23.26.2-slim`

Oracle Database 23ai Free (image gvenzl) — target PL/SQL, dengan Oracle Enterprise Manager Express di port kedua.

| | |
| --- | --- |
| **Dari host** | `localhost:4408` (EM Express `:4409`) |
| **Dari `lds-network`** | `oracle:1521` |
| **UI web** | — |

## Mulai cepat

```bash
# dari container
sqlplus app/$ORACLE_PASSWORD@oracle:1521/FREEPDB1

# dari host
sqlplus app/$ORACLE_PASSWORD@localhost:4408/FREEPDB1
```

## Data & reset

Named volume `oracle-data`.

Reset: `./lds.sh down oracle -v`

## Catatan

- Boot pertama butuh beberapa menit: image membuat database, jadi tunggu healthcheck, jangan restart.
- Pluggable database-nya `FREEPDB1`; `ORACLE_DATABASE` / `ORACLE_USER` / `ORACLE_PASSWORD` membuat schema app.
- EM Express: `http://localhost:4409/em`.

- `ORACLE_PASSWORD` wajib dan mengatur `SYS`/`SYSTEM` (default dev `Oracle-dev-2024!`); `ORACLE_USER` (default `app`) adalah schema aplikasi.
- Boot pertama membuat database (~1–2 menit, beberapa GB disk); container berjalan sebagai uid `54321`, jadi di Linux volume `oracle-data` harus bisa ditulis uid itu.
- `23-slim` mengikuti major 23.x alih-alih mem-pin `23.26.2-slim`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
