# Penpot

**Profile** `penpot` · **toggle** `LDS_ENABLE_PENPOT` · **image** `penpotapp/frontend:2.17.0`

Tool desain dan prototipe open-source (alternatif Figma) — buat tim, desain, dan bagikan prototipe, semuanya lokal.

| | |
| --- | --- |
| **Dari host** | `localhost:4518` |
| **Dari `lds-network`** | `penpot-frontend:8080` |
| **UI web** | `penpot.test` / `localhost:4518` |

## Mulai cepat

```bash
# buka dan daftarkan akun lokal
start http://penpot.test
```

## Data & reset

Bind-mount `data/penpot/assets/`; metadata di Postgres (`lds_penpot`).

Reset: `./lds.sh down penpot -v`

## Catatan

- Tiga container: frontend, backend, exporter; aset di `data/penpot/assets/`.
- Database memakai Postgres bersama (`lds_penpot`), cache Valkey, jadi `penpot` menarik profile tersebut.
- Registrasi aktif di flag dev — akun hanya lokal.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
