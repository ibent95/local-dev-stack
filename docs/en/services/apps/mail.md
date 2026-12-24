# Mailpit (SMTP + inbox)

**Profile** `mail` · **toggle** `LDS_ENABLE_MAIL` · **image** `axllent/mailpit:v1.27`

Catch-all SMTP server with a web inbox: every mail your app sends is captured, rendered and inspectable — nothing leaves the machine.

| | |
| --- | --- |
| **From the host** | UI `localhost:4513` · SMTP `localhost:4514` |
| **From `lds-network`** | `mailpit:1025` (UI `:8025`) |
| **Web UI** | `mail.test` / `localhost:4513` |

## Quick start

```bash
MAIL_HOST=mailpit
MAIL_PORT=1025
MAIL_FROM=dev@lds.test

# inbox: http://localhost:4513
```

## Data & reset

Bind-mounted `data/mailpit/`.

Reset: `rm -rf data/mailpit`

## Notes

- Any username/password is accepted (`MP_SMTP_AUTH_ACCEPT_ANY`), and it works with or without auth.
- Messages persist in `data/mailpit/`.
- Other profiles use it too: Hoppscotch sends its magic links here.

- Messages are stored in `data/mailpit/` via `MP_DATA_FILE`; the SMTP port is `1025` (`localhost:4514`).

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
