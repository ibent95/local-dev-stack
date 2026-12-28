# Vaultwarden

**Profile** `vaultwarden` · **toggle** `LDS_ENABLE_VAULTWARDEN` · **image** `vaultwarden/server:1.34.3`

Bitwarden-compatible password manager — store the dev secrets your projects need, with the official browser extension and CLI pointing at it.

| | |
| --- | --- |
| **From the host** | `localhost:4506` |
| **From `lds-network`** | `vaultwarden:80` |
| **Web UI** | `vaultwarden.test` / `localhost:4506` |

## Quick start

```bash
# server URL for clients / extensions
http://vaultwarden.test

# admin panel (token = VAULTWARDEN_ADMIN_TOKEN)
http://vaultwarden.test/admin
```

## Data & reset

Bind-mounted `data/vaultwarden/`.

Reset: `rm -rf data/vaultwarden`

## Notes

- `VAULTWARDEN_SIGNUPS_ALLOWED` controls self-registration; the first account is the easiest to create with it on.
- The admin panel needs `VAULTWARDEN_ADMIN_TOKEN` (empty disables it).
- HTTP only by default: use it for dev secrets, not production credentials.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
