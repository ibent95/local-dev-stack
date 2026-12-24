# Mailpit (SMTP + inbox)

**Profile** `mail` · **toggle** `LDS_ENABLE_MAIL` · **image** `axllent/mailpit:v1.27`

Server SMTP catch-all dengan inbox web: setiap email yang dikirim app Anda ditangkap, dirender, dan bisa diperiksa — tidak ada yang keluar dari mesin.

| | |
| --- | --- |
| **Dari host** | UI `localhost:4513` · SMTP `localhost:4514` |
| **Dari `lds-network`** | `mailpit:1025` (UI `:8025`) |
| **UI web** | `mail.test` / `localhost:4513` |

## Mulai cepat

```bash
MAIL_HOST=mailpit
MAIL_PORT=1025
MAIL_FROM=dev@lds.test

# inbox: http://localhost:4513
```

## Data & reset

Bind-mount `data/mailpit/`.

Reset: `rm -rf data/mailpit`

## Catatan

- User/password apa pun diterima (`MP_SMTP_AUTH_ACCEPT_ANY`), dan bisa dipakai dengan atau tanpa auth.
- Pesan persisten di `data/mailpit/`.
- Profile lain juga memakainya: Hoppscotch mengirim magic link ke sini.

- Pesan disimpan di `data/mailpit/` lewat `MP_DATA_FILE`; port SMTP `1025` (`localhost:4514`).

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
