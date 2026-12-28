# migrations

SQL migrations applied by `cargo run -- migrate` (SQLx).

- Name files `<version>_<description>.sql`, for example
  `20260101000000_create_notes.sql`. Versions must be unique.
- Files are embedded at compile time and applied once, in filename order.
  Applied versions are tracked in the `_sqlx_migrations` table.
- Keep statements portable across the SQL drivers you enable; or target the
  one driver you deploy (`SQLite`, `PostgreSQL`, `MySQL`/`MariaDB`).
- MongoDB does not use SQL migrations; the command stops with an error.
