"""Apply ``migrations/*.sql`` once each through the configured SQL driver."""

from datetime import datetime, timezone
from pathlib import Path

from config import database as database_config
from src.shared import configure, utility
from src.shared.database import Database


def run() -> None:
    """Apply pending migrations in filename order."""
    config = database_config.load()
    configure("info")
    database = Database(config)
    database.execute(
        "CREATE TABLE IF NOT EXISTS schema_migrations ("
        "version VARCHAR(255) PRIMARY KEY, applied_at VARCHAR(64) NOT NULL)"
    )
    applied = {
        row["version"]
        for row in database.query("SELECT version FROM schema_migrations")
    }
    directory = Path("migrations")
    count = 0
    for path in sorted(directory.glob("*.sql")):
        if path.name in applied:
            continue
        database.run_script(path.read_text(encoding="utf-8"))
        database.execute(
            database.sql(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?, ?)"
            ),
            (path.name, datetime.now(timezone.utc).isoformat(timespec="seconds")),
        )
        count += 1
    utility().info(f"migrations applied ({count} new)")
