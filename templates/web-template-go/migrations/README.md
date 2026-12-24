# migrations

SQL migrations applied by `go run . migrate` (database/sql).

- Name files `<version>_<description>.sql`, for example
  `20260101000000_create_notes.sql`. Versions must be unique.
- Files are embedded at compile time and applied once, in filename order.
  Applied versions are tracked in the `schema_migrations` table.
- Each file runs as one SQL batch. Keep one statement per file when your driver
  does not accept multiple statements in one call.
- Keep statements portable across the drivers you use, or target the one you
  deploy (`SQLite`, `PostgreSQL`, `MySQL`/`MariaDB`).
- MongoDB does not use SQL migrations; the command stops with an error.
