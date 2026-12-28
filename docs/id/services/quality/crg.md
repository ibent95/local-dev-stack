# Code Review Graph (CRG)

**Profile** `crg` · **toggle** `LDS_ENABLE_CRG` · **image** `lds/nginx:1.30`

Kecerdasan kode AI: memindai repo lalu merender graf D3 interaktif berisi file, simbol, dan dependensi, dengan server MCP opsional untuk asisten.

| | |
| --- | --- |
| **Dari host** | `localhost:4530` |
| **Dari `lds-network`** | `crg:8080` |
| **UI web** | `crg.test` / `localhost:4530` |

## Mulai cepat

```bash
# pindai repo -> data/crg/reports/<nama>/
./lds.sh tools crg .

# lihat
start http://crg.test
```

## Data & reset

Bind-mount `data/crg/reports/`.

Reset: `rm -rf data/crg/reports/*`

## Catatan

- Image scanner (`lds/crg`) dibangun dari `configs/crg` — upstream tidak menyediakan image — dan berjalan one-shot, tidak pernah auto-start.
- Database graf ada di dalam repo yang dipindai (`.code-review-graph/`, otomatis gitignore), jadi pemindaian ulang bersifat inkremental.
- Server MCP dan embedding berjalan di host: `pip install code-review-graph`.

- `./lds.sh tools crg <path> myapp` menamai folder laporan (`crg.test/myapp/`); tanpa itu dipakai nama folder.
- `./lds.sh tools crg clear` menghapus semua laporan dari viewer.
- Endpoint MCP dalam container: `docker run -v <repo>:/src -w /src lds/crg:2.3.7 serve`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
