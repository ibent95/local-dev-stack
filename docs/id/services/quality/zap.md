# OWASP ZAP

**Profile** `zap` · **toggle** `LDS_ENABLE_ZAP` · **image** `ghcr.io/zaproxy/zaproxy:stable`

Scanner DAST untuk app yang **sedang berjalan**: desktop ZAP lengkap (WebSwing) di browser, plus port proxy/API untuk otomasi.

| | |
| --- | --- |
| **Dari host** | `localhost:4510` (API `:4512`) |
| **Dari `lds-network`** | `zap:8080` |
| **UI web** | `zap.test` / `localhost:4510` |

## Mulai cepat

```bash
# jalankan UI desktop
./lds.sh zap-webswing
start http://localhost:4510

# atau pakai API
curl -s http://localhost:4512/JSON/core/view/version/
```

## Data & reset

Bind-mount `data/zap/`.

Reset: `./lds.sh restart zap`

## Catatan

- Ia memindai app `*.test` dari dalam network: view dnsmasq kedua di container `dns` (10.99.0.53 di `lds-dnsnet`) menjawab `*.test` dengan IP container proxy.
- Data runtime di-bind-mount di `data/zap/` (`/zap/wrk`, `/home/zap`).
- ZAP menyimpan hasil di sesi lokal; tidak ada data yang dikirim keluar.

- Butuh proxy: jalankan `./lds.sh up proxy zap` dan buka `zap.test/zap` (UI desktop boot lambat saat kunjungan pertama).
- Setelah update stack, rebuild image dns sekali (`./lds.sh up --rebuild proxy`) agar view `*.test` in-network ada.
- Dibatasi `ZAP_MEM_LIMIT` (~2 GB); `ZAP_VERSION` default tag rolling `stable` — pin untuk scan yang reprodusibel.
- App target harus berjalan; ZAP hanya melihat yang hidup.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
