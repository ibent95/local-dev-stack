# draw.io

**Profile** `drawio` · **toggle** `LDS_ENABLE_DRAWIO` · **image** `jgraph/drawio:31.6.1`

diagrams.net self-hosted: diagram arsitektur, flowchart, UML — dibuka offline sehingga tidak ada yang diunggah.

| | |
| --- | --- |
| **Dari host** | `localhost:4535` |
| **Dari `lds-network`** | `drawio:8080` |
| **UI web** | `drawio.test` / `localhost:4535` |

## Mulai cepat

```bash
# dashboard menautkannya dengan flag offline
http://drawio.test/?offline=1&https=0
```

## Data & reset

Tanpa volume — stateless.

Reset: `./lds.sh restart drawio`

## Catatan

- Tanpa `offline=1&https=0` editor mencoba menghubungi cloud draw.io untuk penyimpanan.
- Diagram disimpan ke file sistem atau browser — container tidak menyimpan data.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
