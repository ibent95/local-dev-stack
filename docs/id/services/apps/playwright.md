# Playwright (E2E)

**Profile** `playwright` · **toggle** `LDS_ENABLE_PLAYWRIGHT` · **image** `mcr.microsoft.com/playwright:v1.62.1-noble`

Runner E2E siap pakai dengan browser terinstal, plus viewer untuk laporan HTML.

| | |
| --- | --- |
| **Dari host** | report `:4526` · UI mode `:4527` |
| **Dari `lds-network`** | `playwright-report:8080` |
| **UI web** | `playwright.test` / `localhost:4526` |

## Mulai cepat

```bash
./lds.sh up playwright                             # runner + report viewer
./lds.sh playwright init myapp http://myapp.test   # scaffold data/playwright/projects/myapp
./lds.sh playwright run myapp                      # jalankan test -> laporan HTML
./lds.sh playwright codegen http://myapp.test      # rekam test (butuh TTY)
./lds.sh playwright ui myapp                       # UI Mode di http://localhost:4527
./lds.sh playwright shell                          # shell di dalam runner
```

## Data & reset

Bind-mount `data/playwright/`.

Reset: `rm -rf data/playwright/reports/*`

## Catatan

- Project di `data/playwright/projects/`, laporan HTML di `data/playwright/reports/` (dilayani viewer).
- UI Mode di port 4527 untuk debug langkah-per-langkah.
- Test menjangkau app `*.test` lewat network, jadi pakai `http://myapp.test` di dalam container.

- `init` mem-pin `@playwright/test` ke versi Playwright image runner dan menulis ulang URL target.
- `run` pertama menjalankan `npm install` di dalam container; browser sudah ada di image, jadi tidak perlu `npx playwright install`.
- Laporan ditulis ke `data/playwright/reports/<name>/` dan dilayani di `playwright.test/<name>`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
