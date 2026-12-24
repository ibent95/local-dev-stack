# SQL Server 2025

**Profile** `mssql` · **toggle** `LDS_ENABLE_MSSQL` · **image** `mcr.microsoft.com/mssql/server:2025-latest`

Microsoft SQL Server 2025 Developer edition — the T-SQL target for projects that must match a SQL Server deployment.

| | |
| --- | --- |
| **From the host** | `localhost:4407` |
| **From `lds-network`** | `mssql:1433` |
| **Web UI** | — |

## Quick start

```bash
# from a container
sqlcmd -S mssql -U sa -P "$MSSQL_SA_PASSWORD"

# from the host
sqlcmd -S localhost,4407 -U sa -P "$MSSQL_SA_PASSWORD"
```

## Data & reset

Named volume `mssql-data`.

Reset: `./lds.sh down mssql -v`

## Notes

- Only SQL authentication is enabled; the password is `MSSQL_SA_PASSWORD` (the image rejects weak ones at boot).
- `MSSQL_PID` selects the edition (Developer by default).

- `MSSQL_SA_PASSWORD` must meet the SQL Server policy (8+ chars, 3 of 4: upper / lower / digit / symbol) or the server exits on boot; the dev default is `Lds-dev-2024!`.
- `MSSQL_MEM_LIMIT` must stay **≥ 2g**.
- Tags follow `<year>-latest`; the previous major is still published as `2022-latest` if you need it.

---

Back to [`19 · Using the stack from your own project`](../../19-using-services.md) or the [ports map](../../12-ports.md).
