# Migrations

Add SQL files here (`<version>_<name>.sql`) and run once each with:

```bash
python main.py migrate
# or inside the dev container:
docker compose exec python python main.py migrate
```

Applied versions are recorded in `schema_migrations`. Attribute names depend
on the configured driver, so write SQL that works for your database (SQLite is
the default).
