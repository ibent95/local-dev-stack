"""Open the SQL connection and ping it; a failed ping stops startup."""

from config.database import Database as DatabaseConfig
from src.shared.database import Database


def configure(config: DatabaseConfig) -> Database:
    database = Database(config)
    database.ping()
    return database
