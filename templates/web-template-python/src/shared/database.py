"""SQL connection wrapper for SQLite, PostgreSQL and MySQL/MariaDB.

A connection is opened per operation (thread-safe for the threaded HTTP
server). SQLite uses the stdlib ``sqlite3``; PostgreSQL uses ``pg8000`` and
MySQL/MariaDB use ``PyMySQL`` (both pure-Python packages listed in
``requirements.txt``).
"""

from pathlib import Path

from config.database import Database as DatabaseConfig


class DatabaseError(RuntimeError):
    """A database operation failed."""


class Database:
    """Small DB-API wrapper with a driver-neutral placeholder."""

    def __init__(self, config: DatabaseConfig) -> None:
        self.config = config
        self.driver = "postgres" if config.driver == "postgresql" else config.driver

    @property
    def placeholder(self) -> str:
        return "?" if self.driver == "sqlite" else "%s"

    def sql(self, query: str) -> str:
        """Convert ``?`` placeholders to the driver's format."""
        return query if self.driver == "sqlite" else query.replace("?", "%s")

    def _connect(self):
        if self.driver == "sqlite":
            import sqlite3

            path = self.config.database
            if path != ":memory:":
                parent = Path(path).parent
                if str(parent):
                    parent.mkdir(parents=True, exist_ok=True)
            connection = sqlite3.connect(path, check_same_thread=False, timeout=10)
            return connection
        if self.driver == "postgres":
            try:
                import pg8000.dbapi as pg8000
            except ImportError as error:
                raise DatabaseError(
                    "PostgreSQL support requires the 'pg8000' package (pip install -r requirements.txt)"
                ) from error
            return pg8000.connect(
                user=self.config.username,
                password=self.config.password or "",
                host=self.config.host,
                port=self.config.port,
                database=self.config.database,
            )
        if self.driver in ("mysql", "mariadb"):
            try:
                import pymysql
            except ImportError as error:
                raise DatabaseError(
                    "MySQL/MariaDB support requires the 'PyMySQL' package (pip install -r requirements.txt)"
                ) from error
            return pymysql.connect(
                host=self.config.host,
                port=self.config.port,
                user=self.config.username,
                password=self.config.password or "",
                database=self.config.database,
                charset="utf8mb4",
                autocommit=False,
                connect_timeout=10,
            )
        raise DatabaseError(f"unsupported database driver {self.driver!r}")

    def ping(self) -> None:
        """Raise DatabaseError when the database does not answer."""
        try:
            connection = self._connect()
            try:
                cursor = connection.cursor()
                cursor.execute("SELECT 1")
                cursor.fetchone()
                cursor.close()
            finally:
                connection.close()
        except DatabaseError:
            raise
        except Exception as error:
            raise DatabaseError(f"database connection failed: {error}") from error

    def execute(self, query: str, params: tuple = ()) -> None:
        """Run a statement and commit."""
        connection = self._connect()
        try:
            cursor = connection.cursor()
            cursor.execute(query, params)
            connection.commit()
            cursor.close()
        except Exception as error:
            connection.rollback()
            raise DatabaseError(f"database statement failed: {error}") from error
        finally:
            connection.close()

    def query(self, query: str, params: tuple = ()) -> list[dict]:
        """Run a SELECT and return dictionaries keyed by column name."""
        connection = self._connect()
        try:
            cursor = connection.cursor()
            cursor.execute(query, params)
            columns = [column[0] for column in cursor.description or []]
            rows = [dict(zip(columns, row)) for row in cursor.fetchall()]
            cursor.close()
            return rows
        except Exception as error:
            raise DatabaseError(f"database query failed: {error}") from error
        finally:
            connection.close()

    def run_script(self, script: str) -> None:
        """Run a SQL script that may contain several statements."""
        if self.driver == "sqlite":
            connection = self._connect()
            try:
                connection.executescript(script)
                connection.commit()
            except Exception as error:
                connection.rollback()
                raise DatabaseError(f"database script failed: {error}") from error
            finally:
                connection.close()
            return
        for statement in script.split(";"):
            cleaned = statement.strip()
            if cleaned:
                self.execute(cleaned)

    def close(self) -> None:
        """No persistent connection is held."""
