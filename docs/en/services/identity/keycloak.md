# Keycloak

**Profile** `keycloak` · **toggle** `LDS_ENABLE_KEYCLOAK` · **image** `dhi.io/keycloak:26.8.1`

One OIDC/OAuth2 issuer for every project. The realm `lds` ships the clients `lds-web` (public SPA, PKCE S256) and `lds-api` (confidential, service account), the roles `admin` / `developer` / `viewer`, and user federation against LLDAP.

| | |
| --- | --- |
| **From the host** | `localhost:4546` |
| **From `lds-network`** | `keycloak:8080` (metrics `:9000`) |
| **Web UI** | `auth.test` / `localhost:4546` |

## Quick start

```bash
# browser side
OIDC_ISSUER=http://auth.test/realms/lds
OIDC_CLIENT_ID=lds-web
OIDC_REDIRECT_URI=http://myapp.test/auth/callback

# server side
OIDC_ISSUER_INTERNAL=http://keycloak:8080/realms/lds
OIDC_CLIENT_SECRET=<KEYCLOAK_API_CLIENT_SECRET>   # lds-api only
```

## Data & reset

Realm import bind-mounted from `configs/keycloak/import/`; metadata in Postgres (`lds_keycloak`).

Reset: `./lds.sh rm keycloak`

## Notes

- Validate the `iss` claim against `KEYCLOAK_PUBLIC_URL` + `/realms/lds` — tokens are minted with the public URL even when you fetch JWKS through `keycloak:8080`.
- Open the admin console at the pinned origin (`auth.test`), not `localhost:4546`: the third-party-cookie check iframe is built from that URL.
- Admin login: `KEYCLOAK_ADMIN` / `KEYCLOAK_ADMIN_PASSWORD` (created only on an empty database).
- Metadata is the shared Postgres (`lds_keycloak`); the realm is imported on first boot only, so after editing `configs/keycloak/import/lds-realm.json` run `./lds.sh rm keycloak && ./lds.sh up keycloak`.
- Users live in LLDAP (`ldap://lldap:3890`), imported on first login and fully synced every 5 minutes.

- The exact failure on the wrong origin is keycloak.js *"Timeout when waiting for 3rd party check iframe message."* — the check iframe URL is built from `KEYCLOAK_PUBLIC_URL` and its CSP is `frame-src 'self'`.
- `KC_BOOTSTRAP_ADMIN_USERNAME` / `KC_BOOTSTRAP_ADMIN_PASSWORD` create the admin, and only on an empty database; `start-dev` is deliberate for local HTTP but still uses Postgres, not the H2 dev file.
- Federation uses `importEnabled=true` and `fullSyncPeriod=300` in `configs/keycloak/import/lds-realm.json` (full sync every 5 minutes); *Sync all users* pulls immediately.
- Editing the realm only applies to a fresh import — if the realm already exists, wipe `lds_keycloak` too, otherwise `--import-realm` skips it.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
