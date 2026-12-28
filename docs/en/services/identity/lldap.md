# LLDAP

**Profile** `lldap` · **toggle** `LDS_ENABLE_LLDAP` · **image** `lldap/lldap:2026-09-22`

Lightweight LDAP directory with a web admin UI. It is the user source Keycloak federates; SQLite storage in `data/lldap/`.

| | |
| --- | --- |
| **From the host** | LDAP `localhost:4537` |
| **From `lds-network`** | `lldap:3890` |
| **Web UI** | — |

## Quick start

```bash
# LDAP clients (Keycloak, DBX, apps)
ldap://lldap:3890
uid=admin,ou=people,dc=lds,dc=test

# bind with LLDAP_ADMIN_PASSWORD (default adminadmin)
```

## Data & reset

Bind-mounted `data/lldap/` (SQLite).

Reset: `rm -rf data/lldap`

## Notes

- Users live under `ou=people,<LLDAP_BASE_DN>`; each one has a `uid` that Keycloak uses as username and UUID.
- The web UI is deliberately **not** proxied — manage users through it on the container network or via LDAP (DBX has an LDAP connection).
- The stack password policy wants 8+ characters, so `admin` is not accepted as a password.

- `LLDAP_JWT_SECRET` and `LLDAP_KEY_SEED` ship as dev-only defaults — override both before anything beyond local experiments.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
