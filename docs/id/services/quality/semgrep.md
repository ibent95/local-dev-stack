# Semgrep

**Profile** `semgrep` · **toggle** `LDS_ENABLE_SEMGREP` · **image** `lds/nginx:1.30`

Dashboard temuan SAST: tile severity, rincian rule/file/tag, filter facet, temuan yang bisa dibuka dengan potongan kode, dan laporan cetak lengkap.

| | |
| --- | --- |
| **Dari host** | `localhost:4505` |
| **Dari `lds-network`** | `semgrep:8080` |
| **UI web** | `semgrep.test` / `localhost:4505` |

## Mulai cepat

```bash
# scan folder (menulis data/semgrep/reports/report.sarif)
./lds.sh tools semgrep .

# lihat
start http://semgrep.test
```

## Data & reset

Bind-mount `data/semgrep/reports/`.

Reset: `rm -rf data/semgrep/reports/*`

## Catatan

- Scanner adalah profile one-shot terpisah (`semgrep-scan`) dengan image `semgrep/semgrep`, jadi tidak pernah ikut start bersama viewer.
- `SEMGREP_RULES` berupa daftar dipisah koma (satu `--config` per item, default `p/default,p/security-audit`); `SEMGREP_SEVERITY` menyaring, `SEMGREP_ERROR=1` keluar non-zero bila ada temuan.

- `./lds.sh tools semgrep clear` menghapus SARIF dan metadata scan saat ini dari viewer.
- Wrapper memakai `docker run` (bukan `docker compose run`) karena parser `-v` Compose memecah pada `:` di path Windows seperti `D:\…`.
- Ruleset `auto` butuh metrics **aktif** (mengunggah metadata project ke semgrep.dev untuk memilih rule); paket registry tetap diunduh saat scan mulai.
- `./lds.sh up semgrep` hanya pre-pull image scanner — paksa dengan `docker compose --profile semgrep-scan pull semgrep-scan`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
