# SQL Server 2025

**Profile** `mssql` · **toggle** `LDS_ENABLE_MSSQL` · **image** `mcr.microsoft.com/mssql/server:2025-latest`

Microsoft SQL Server 2025 edisi Developer — target T-SQL untuk project yang harus sama dengan deployment SQL Server.

| | |
| --- | --- |
| **Dari host** | `localhost:4407` |
| **Dari `lds-network`** | `mssql:1433` |
| **UI web** | — |

## Mulai cepat

```bash
# dari container
sqlcmd -S mssql -U sa -P "$MSSQL_SA_PASSWORD"

# dari host
sqlcmd -S localhost,4407 -U sa -P "$MSSQL_SA_PASSWORD"
```

## Data & reset

Named volume `mssql-data`.

Reset: `./lds.sh down mssql -v`

## Catatan

- Hanya autentikasi SQL; password `MSSQL_SA_PASSWORD` (image menolak password lemah saat boot).
- `MSSQL_PID` memilih edisi (default Developer).

- `MSSQL_SA_PASSWORD` harus memenuhi kebijakan SQL Server (8+ karakter, 3 dari 4: huruf besar / kecil / angka / simbol) atau server berhenti saat boot; default dev `Lds-dev-2024!`.
- `MSSQL_MEM_LIMIT` harus **≥ 2g**.
- Tag mengikuti `<tahun>-latest`; major sebelumnya masih tersedia sebagai `2022-latest` bila perlu.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
