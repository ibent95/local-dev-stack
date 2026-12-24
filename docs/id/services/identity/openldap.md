# OpenLDAP

**Profile** `openldap` · **toggle** `LDS_ENABLE_OPENLDAP` · **image** `cleanstart/openldap:2.7.1-dev`

OpenLDAP 2.7 yang patuh standar tanpa UI web sama sekali — untuk menguji app terhadap direktori sungguhan. Boot pertama menyiapkan config dan admin dari `configs/openldap/`.

| | |
| --- | --- |
| **Dari host** | `localhost:4540` |
| **Dari `lds-network`** | `openldap:389` |
| **UI web** | — |

## Mulai cepat

```bash
ldap://openldap:389
cn=admin,dc=lds,dc=test
# password bind: OPENLDAP_ADMIN_PASSWORD (default adminadmin)
```

## Data & reset

Bind-mount `data/openldap/`.

Reset: `rm -rf data/openldap`

## Catatan

- Base DN dan admin DN dari `OPENLDAP_BASE_DN` / `OPENLDAP_ADMIN_DN`.
- Kelola entri dengan tool LDAP apa pun — DBX menyediakan koneksi `OpenLDAP (LDS)`.
- Data di-bind-mount di `data/openldap/`; menghapusnya menjalankan ulang bootstrap pada start berikutnya.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
