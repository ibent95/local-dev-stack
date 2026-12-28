# ImgCompress

**Profile** `imgcompress` · **toggle** `LDS_ENABLE_IMGCOMPRESS` · **image** `karimz1/imgcompress:0.9.0`

Image toolbox: 70+ formats, bulk compression, image-to-PDF and local-AI background removal. Stateless and memory-capped.

| | |
| --- | --- |
| **From the host** | `localhost:4539` |
| **From `lds-network`** | `imgcompress:5000` |
| **Web UI** | `imgcompress.test` / `localhost:4539` |

## Quick start

```bash
# open it
start http://imgcompress.test
```

## Data & reset

No volume — stateless.

Reset: `./lds.sh restart imgcompress`

## Notes

- Hardened DHI-based single container; no volume, so nothing to clean up.
- Background removal runs a local model — the first conversion is slower.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
