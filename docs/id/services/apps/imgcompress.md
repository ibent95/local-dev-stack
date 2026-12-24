# ImgCompress

**Profile** `imgcompress` · **toggle** `LDS_ENABLE_IMGCOMPRESS` · **image** `karimz1/imgcompress:0.9.0`

Toolbox gambar: 70+ format, kompresi massal, image-to-PDF, dan hapus background dengan AI lokal. Stateless dan dibatasi memori.

| | |
| --- | --- |
| **Dari host** | `localhost:4539` |
| **Dari `lds-network`** | `imgcompress:5000` |
| **UI web** | `imgcompress.test` / `localhost:4539` |

## Mulai cepat

```bash
# buka
start http://imgcompress.test
```

## Data & reset

Tanpa volume — stateless.

Reset: `./lds.sh restart imgcompress`

## Catatan

- Satu container berbasis DHI yang di-hardening; tanpa volume, tidak ada yang perlu dibersihkan.
- Hapus background memakai model lokal — konversi pertama lebih lambat.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
