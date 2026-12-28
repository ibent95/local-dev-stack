# Edge proxy & DNS

**Profile** `proxy` · **toggle** `LDS_ENABLE_PROXY` · **image** `nginxproxy/nginx-proxy:1.11`

Router tepi: `nginx-proxy` menemukan container otomatis dan melayani `*.test`, sementara dnsmasq menjawab `*.test` → `127.0.0.1`. Untuk project biasa Anda tidak pernah menyentuh vhost.

| | |
| --- | --- |
| **Dari host** | `localhost:80` (443 with HTTPS) |
| **Dari `lds-network`** | `proxy:80` |
| **UI web** | — |

## Mulai cepat

```bash
# container dengan dua variabel ini otomatis dilayani di http://nama.test
VIRTUAL_HOST=myapp.test
VIRTUAL_PORT=3000
# dan harus ikut network bersama
networks: [lds-network]
```

## Data & reset

Tanpa volume data; Docker socket di-mount agar bisa memantau container.

Reset: `./lds.sh restart proxy`

## Catatan

- dnsmasq berjalan di port host 53 (UDP/TCP) dan butuh DNS adapter diarahkan ke `127.0.0.1` — atau pakai `./lds.sh hosts-sync`.
- `DEFAULT_HOST` menangani request untuk nama tak dikenal; `configs/proxy/vhost.d/` menyimpan override per host.
- HTTPS adalah overlay, bukan profile: `LDS_ENABLE_HTTPS=true` menambah listener 443 dengan sertifikat `*.test` (`./lds.sh certs`). Lihat [`14 · DNS`](../../14-dns.md).

- `WEB_HOST_PORT` (default `80`) adalah port edge yang dipublikasikan; `DNS_HOST_PORT` (default `53`, UDP **dan** TCP) adalah port dnsmasq.
- Sufiks `.test` di-hard-code di **dua** tempat — `configs/nginx/default.conf` dan `configs/dns/dnsmasq.conf`; ubah keduanya bersamaan atau nama berhenti resolve.
- `proxy` juga profile yang tepat untuk app non-PHP (Go, Node, Java): ia dipakai bersama `php`, jadi runtime PHP tidak perlu hanya untuk mendapat `<name>.test`.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
