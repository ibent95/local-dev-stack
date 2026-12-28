# OpenLDAP

**Profile** `openldap` · **toggle** `LDS_ENABLE_OPENLDAP` · **image** `cleanstart/openldap:2.7.1-dev`

Standards-compliant OpenLDAP 2.7 with no web UI at all — for testing apps against a real directory. First boot bootstraps the config and admin from `configs/openldap/`.

| | |
| --- | --- |
| **From the host** | `localhost:4540` |
| **From `lds-network`** | `openldap:389` |
| **Web UI** | — |

## Quick start

```bash
ldap://openldap:389
cn=admin,dc=lds,dc=test
# bind password: OPENLDAP_ADMIN_PASSWORD (default adminadmin)
```

## Data & reset

Bind-mounted `data/openldap/`.

Reset: `rm -rf data/openldap`

## Notes

- Base DN and admin DN come from `OPENLDAP_BASE_DN` / `OPENLDAP_ADMIN_DN`.
- Manage entries with any LDAP tool — DBX ships an `OpenLDAP (LDS)` connection.
- Data is bind-mounted in `data/openldap/`; deleting it re-runs the bootstrap on the next start.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
