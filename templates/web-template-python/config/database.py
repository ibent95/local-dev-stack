"""``DB_*`` settings: choose the SQL driver and connection fields.

SQLite at data/app.db is the default. PostgreSQL and MySQL/MariaDB use the
network settings (DB_HOST, DB_PORT, DB_DATABASE, DB_USERNAME, DB_PASSWORD).
"""

from dataclasses import dataclass

from .env import ConfigError, port, setting

DRIVERS = ("sqlite", "postgres", "postgresql", "mysql", "mariadb")


@dataclass(frozen=True)
class Database:
    """Validated SQL connection settings."""

    driver: str
    database: str
    host: str | None = None
    port: int | None = None
    username: str | None = None
    password: str | None = None


def _normalize(value: str) -> str:
    lowered = value.strip().lower()
    if lowered == "postgresql":
        return "postgres"
    return lowered


def load() -> Database:
    """Read DB_DRIVER and the DB_* fields."""
    driver = setting("DB_DRIVER")
    legacy = setting("DB_CONNECTION")
    legacy_url = setting("DATABASE_URL")
    if driver is None:
        if legacy is not None:
            raise ConfigError(
                "DB_CONNECTION was renamed; set DB_DRIVER to its previous value"
            )
        if legacy_url is not None:
            raise ConfigError(
                "DATABASE_URL is no longer supported; configure DB_DRIVER and DB_* instead"
            )
        driver = "sqlite"
    elif legacy is not None and _normalize(driver) != _normalize(legacy):
        raise ConfigError(
            "DB_DRIVER and legacy DB_CONNECTION disagree; remove DB_CONNECTION"
        )

    driver = driver.strip().lower()
    if driver not in DRIVERS:
        raise ConfigError(
            "DB_DRIVER must be sqlite, postgres, postgresql, mysql, or mariadb"
        )

    if driver == "sqlite":
        return Database(
            driver="sqlite",
            database=setting("DB_DATABASE") or "data/app.db",
        )

    if driver in ("postgres", "postgresql"):
        default_host, default_port = "postgres", 5432
    elif driver == "mariadb":
        default_host, default_port = "mariadb", 3306
    else:
        default_host, default_port = "mysql", 3306

    return Database(
        driver=_normalize(driver),
        host=setting("DB_HOST") or default_host,
        port=port("DB_PORT", default_port),
        database=setting("DB_DATABASE") or "app",
        username=setting("DB_USERNAME") or "app",
        password=setting("DB_PASSWORD"),
    )
