# Keycloak

**Profile** `keycloak` · **toggle** `LDS_ENABLE_KEYCLOAK` · **image** `dhi.io/keycloak:26.8.1`

Satu issuer OIDC/OAuth2 untuk semua project. Realm `lds` membawa client `lds-web` (SPA publik, PKCE S256) dan `lds-api` (confidential, service account), role `admin` / `developer` / `viewer`, serta federasi user ke LLDAP.

| | |
| --- | --- |
| **Dari host** | `localhost:4546` |
| **Dari `lds-network`** | `keycloak:8080` (metrics `:9000`) |
| **UI web** | `auth.test` / `localhost:4546` |

## Mulai cepat

```bash
# sisi browser
OIDC_ISSUER=http://auth.test/realms/lds
OIDC_CLIENT_ID=lds-web
OIDC_REDIRECT_URI=http://myapp.test/auth/callback

# sisi server
OIDC_ISSUER_INTERNAL=http://keycloak:8080/realms/lds
OIDC_CLIENT_SECRET=<KEYCLOAK_API_CLIENT_SECRET>   # hanya lds-api
```

## Data & reset

Import realm dari `configs/keycloak/import/`; metadata di Postgres (`lds_keycloak`).

Reset: `./lds.sh rm keycloak`

## Catatan

- Validasi klaim `iss` terhadap `KEYCLOAK_PUBLIC_URL` + `/realms/lds` — token diterbitkan dengan URL publik walaupun JWKS diambil lewat `keycloak:8080`.
- Buka admin console di origin yang di-pin (`auth.test`), bukan `localhost:4546`: iframe pengecekan third-party-cookie dibangun dari URL itu.
- Login admin: `KEYCLOAK_ADMIN` / `KEYCLOAK_ADMIN_PASSWORD` (dibuat hanya pada database kosong).
- Metadata di Postgres bersama (`lds_keycloak`); realm diimpor hanya saat boot pertama, jadi setelah mengubah `configs/keycloak/import/lds-realm.json` jalankan `./lds.sh rm keycloak && ./lds.sh up keycloak`.
- User ada di LLDAP (`ldap://lldap:3890`), diimpor saat login pertama dan disinkronkan penuh setiap 5 menit.

- Gejala persis saat origin salah: keycloak.js *"Timeout when waiting for 3rd party check iframe message."* — URL iframe check dibangun dari `KEYCLOAK_PUBLIC_URL` dan CSP-nya `frame-src 'self'`.
- `KC_BOOTSTRAP_ADMIN_USERNAME` / `KC_BOOTSTRAP_ADMIN_PASSWORD` membuat admin, dan hanya pada database kosong; `start-dev` memang disengaja untuk HTTP lokal, tapi tetap memakai Postgres, bukan file H2.
- Federasi memakai `importEnabled=true` dan `fullSyncPeriod=300` di `configs/keycloak/import/lds-realm.json` (sinkron penuh tiap 5 menit); *Sync all users* menariknya segera.
- Mengedit realm hanya berlaku pada import baru — kalau realm sudah ada, hapus juga `lds_keycloak`, kalau tidak `--import-realm` melewatinya.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
