# Migrations

Put ordered SQL files here (`001_create_users.sql`, `002_add_index.sql`, ...).
Apply pending files once each with:

```bash
php cli.php migrate
# or, inside the dev container:
docker compose exec app php cli.php migrate
```

Applied versions are recorded in the `schema_migrations` table. Each file runs
in a transaction, so a failing statement rolls back its file. Write one simple
SQL statement per `;` (the runner splits on semicolons).
