# Trivy

**Profile** `trivy` · **toggle** `LDS_ENABLE_TRIVY` · **image** `lds/nginx:1.30`

Viewer laporan scanner CVE/SCA: pindai filesystem, dependency tree, atau image container, lalu baca laporan HTML di browser.

| | |
| --- | --- |
| **Dari host** | `localhost:4511` |
| **Dari `lds-network`** | `trivy:8080` |
| **UI web** | `trivy.test` / `localhost:4511` |

## Mulai cepat

```bash
# scan folder
./lds.sh tools trivy .
# scan image
./lds.sh tools trivy image myapp:latest

# lihat
start http://trivy.test
```

## Data & reset

Bind-mount `data/trivy/` (report + cache).

Reset: `rm -rf data/trivy/reports/*`

## Catatan

- Seperti Semgrep, scanner-nya profile one-shot sendiri (`trivy-scan`) dan tidak pernah auto-start.
- Database kerentanan di-cache di `data/trivy/cache`, jadi scan berulang cepat.

- Knob: `TRIVY_SCANNERS` (default `vuln,misconfig,secret,license`), `TRIVY_SEVERITY`, `TRIVY_IGNORE_UNFIXED=1` (hanya yang bisa diperbaiki), `TRIVY_DETECTION_PRIORITY=comprehensive`, dan `TRIVY_EXIT_CODE=1` untuk menggagalkan CI (laporan tetap ditulis dulu).
- `./lds.sh tools trivy clear` mereset laporan dan metadata saat ini.
- Scan dijalankan lewat `docker run` agar path drive-letter Windows ter-mount benar.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
