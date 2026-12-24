# ERPNext

**Profile** `erpnext` · **toggle** `LDS_ENABLE_ERPNEXT` · **image** `frappe/erpnext:v16.31.1`

ERP open-source lengkap di Frappe (akuntansi, stok, HR, CRM) — profile terberat di stack, sekitar 8 container plus dua bootstrap one-shot.

| | |
| --- | --- |
| **Dari host** | `localhost:4529` |
| **Dari `lds-network`** | `erpnext-frontend:8080` |
| **UI web** | `erpnext.test` / `localhost:4529` |

## Mulai cepat

```bash
# kunjungan pertama: login sebagai Administrator
# password: ERPNEXT_ADMIN_PASSWORD, site: ERPNEXT_SITE
start http://erpnext.test
```

## Data & reset

Bind-mount `data/erpnext/{sites,logs}`; data di Postgres/MariaDB.

Reset: `./lds.sh down erpnext -v`

## Catatan

- Database: Postgres bersama secara default (`ERPNEXT_DB_TYPE=postgres`), atau MariaDB dengan `ERPNEXT_DB_TYPE=mariadb`.
- Queue memakai Redis logical DB 5 dan 6; site dan log di-bind-mount di `data/erpnext/`.
- Perkirakan RAM 3–6 GB dan pull image multi-GB; bootstrap create-site hanya jalan saat boot pertama.

- Dukungan Postgres resmi tapi masih baru (port 2026, ~4.200 query diaudit): alur inti accounting/CRM/HR teruji, laporan long-tail bisa bermasalah — ganti `ERPNEXT_DB_TYPE=mariadb` bila itu terjadi.
- Redis logical DB: `ERPNEXT_REDIS_CACHE_DB` (5) dan `ERPNEXT_REDIS_QUEUE_DB` (6); setiap batas memori `ERPNEXT_*_MEM_LIMIT`.
- Profile ini juga menjalankan `erpnext-websocket` (Socket.IO realtime), `erpnext-worker-long`, `erpnext-scheduler`, plus one-shot `erpnext-configurator` / `erpnext-create-site`.
- Di Linux, `data/erpnext/` harus bisa ditulis uid `1000` (user `frappe`) atau pembuatan site gagal.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
