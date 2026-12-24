# ERPNext

**Profile** `erpnext` · **toggle** `LDS_ENABLE_ERPNEXT` · **image** `frappe/erpnext:v16.31.1`

Full open-source ERP on Frappe (accounting, stock, HR, CRM) — the heaviest profile in the stack, with ~8 containers and two one-shot bootstraps.

| | |
| --- | --- |
| **From the host** | `localhost:4529` |
| **From `lds-network`** | `erpnext-frontend:8080` |
| **Web UI** | `erpnext.test` / `localhost:4529` |

## Quick start

```bash
# first visit: log in as Administrator
# password: ERPNEXT_ADMIN_PASSWORD, site: ERPNEXT_SITE
start http://erpnext.test
```

## Data & reset

Bind-mounted `data/erpnext/{sites,logs}`; data in Postgres/MariaDB.

Reset: `./lds.sh down erpnext -v`

## Notes

- Database: the shared Postgres by default (`ERPNEXT_DB_TYPE=postgres`), or MariaDB with `ERPNEXT_DB_TYPE=mariadb`.
- Queues use Redis logical DBs 5 and 6; the site and logs are bind-mounted in `data/erpnext/`.
- Expect 3–6 GB RAM and multi-GB image pulls; the create-site bootstrap only runs on the first boot.

- Postgres support is official but new (2026 port, ~4,200 queries audited): core accounting/CRM/HR flows are tested, long-tail reports may still misbehave — switch `ERPNEXT_DB_TYPE=mariadb` if one does.
- Redis logical DBs are `ERPNEXT_REDIS_CACHE_DB` (5) and `ERPNEXT_REDIS_QUEUE_DB` (6); every memory cap is `ERPNEXT_*_MEM_LIMIT`.
- The profile also runs `erpnext-websocket` (Socket.IO realtime), `erpnext-worker-long`, `erpnext-scheduler`, plus the `erpnext-configurator` / `erpnext-create-site` one-shots.
- On Linux, `data/erpnext/` must be writable by uid `1000` (the `frappe` user) or site creation fails.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
