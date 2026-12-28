# DrawDB

**Profile** `drawdb` · **toggle** `LDS_ENABLE_DRAWDB` · **image** `ghcr.io/drawdb-io/drawdb:v1.7.0`

Desainer ER/schema di browser: gambar tabel dan relasi, lalu ekspor DDL SQL untuk database stack mana pun.

| | |
| --- | --- |
| **Dari host** | `localhost:4502` |
| **Dari `lds-network`** | `drawdb:80` |
| **UI web** | — |

## Mulai cepat

```bash
# buka — pakai localhost, BUKAN drawdb.test
start http://localhost:4502
```

## Data & reset

Tanpa volume — diagram ada di browser.

Reset: `./lds.sh restart drawdb`

## Catatan

- Butuh `crypto.randomUUID` yang mensyaratkan secure context — `http://drawdb.test` tidak memenuhinya, `localhost` memenuhi.
- Diagram disimpan di browser, bukan di volume.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
