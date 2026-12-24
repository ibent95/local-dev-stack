# LLDAP

**Profile** `lldap` · **toggle** `LDS_ENABLE_LLDAP` · **image** `lldap/lldap:2026-09-22`

Direktori LDAP ringan dengan UI admin web. Menjadi sumber user yang difederasi Keycloak; penyimpanan SQLite di `data/lldap/`.

| | |
| --- | --- |
| **Dari host** | LDAP `localhost:4537` |
| **Dari `lds-network`** | `lldap:3890` |
| **UI web** | — |

## Mulai cepat

```bash
# client LDAP (Keycloak, DBX, app)
ldap://lldap:3890
uid=admin,ou=people,dc=lds,dc=test

# bind dengan LLDAP_ADMIN_PASSWORD (default adminadmin)
```

## Data & reset

Bind-mount `data/lldap/` (SQLite).

Reset: `rm -rf data/lldap`

## Catatan

- User berada di `ou=people,<LLDAP_BASE_DN>`; tiap user punya `uid` yang dipakai Keycloak sebagai username dan UUID.
- UI web sengaja **tidak** di-proxy — kelola user lewat UI di network container atau via LDAP (DBX punya koneksi LDAP).
- Kebijakan password stack mensyaratkan 8+ karakter, jadi `admin` ditolak.

- `LLDAP_JWT_SECRET` dan `LLDAP_KEY_SEED` hanya default dev — override keduanya sebelum dipakai lebih dari eksperimen lokal.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
