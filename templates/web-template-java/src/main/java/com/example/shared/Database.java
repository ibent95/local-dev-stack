package com.example.shared;

import java.nio.file.Files;
import java.nio.file.Path;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.ResultSetMetaData;
import java.sql.SQLException;
import java.sql.Statement;
import java.sql.Types;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;

/** JDBC wrapper for SQLite, PostgreSQL and MySQL/MariaDB. */
public final class Database {

    /** Work that runs inside one transaction. */
    @FunctionalInterface
    public interface ConnectionWork {
        void run(Connection connection) throws SQLException;
    }

    private static final Set<String> LOADED_DRIVERS = ConcurrentHashMap.newKeySet();

    private final com.example.config.Database config;

    public Database(com.example.config.Database config) {
        this.config = config;
    }

    /** Normalized driver: sqlite, postgres or mariadb (mysql uses the MariaDB driver). */
    public String driver() {
        return config.driver();
    }

    private String jdbcUrl() {
        return switch (config.driver()) {
            case "sqlite" -> {
                String path = config.database();
                if (path.equals(":memory:")) {
                    yield "jdbc:sqlite::memory:";
                }
                Path absolute = Path.of(path).toAbsolutePath().normalize();
                try {
                    Path parent = absolute.getParent();
                    if (parent != null) {
                        Files.createDirectories(parent);
                    }
                } catch (Exception error) {
                    throw new DatabaseException(
                            "cannot create SQLite directory: " + error.getMessage(), error);
                }
                yield "jdbc:sqlite:" + absolute;
            }
            case "postgres" -> "jdbc:postgresql://" + config.host() + ":" + config.port()
                    + "/" + config.database();
            default -> "jdbc:mariadb://" + config.host() + ":" + config.port()
                    + "/" + config.database();
        };
    }

    private Connection connect() {
        String driverClass = switch (config.driver()) {
            case "sqlite" -> "org.sqlite.JDBC";
            case "postgres" -> "org.postgresql.Driver";
            default -> "org.mariadb.jdbc.Driver";
        };
        try {
            if (LOADED_DRIVERS.add(driverClass)) {
                Class.forName(driverClass);
            }
            String url = jdbcUrl();
            if (config.driver().equals("sqlite")) {
                return DriverManager.getConnection(url);
            }
            return DriverManager.getConnection(url, config.username(),
                    config.password() == null ? "" : config.password());
        } catch (ClassNotFoundException error) {
            throw new DatabaseException(
                    "JDBC driver is missing: " + driverClass, error);
        } catch (SQLException error) {
            throw new DatabaseException(
                    "database connection failed: " + error.getMessage(), error);
        }
    }

    private static void bind(PreparedStatement statement, Object... params) throws SQLException {
        if (params == null) {
            return;
        }
        for (int i = 0; i < params.length; i++) {
            if (params[i] == null) {
                statement.setNull(i + 1, Types.NULL);
            } else {
                statement.setObject(i + 1, params[i]);
            }
        }
    }

    /** Raise DatabaseException when the database does not answer. */
    public void ping() {
        try (Connection connection = connect();
                Statement statement = connection.createStatement();
                ResultSet result = statement.executeQuery("SELECT 1")) {
            result.next();
        } catch (SQLException error) {
            throw new DatabaseException(
                    "database connection failed: " + error.getMessage(), error);
        }
    }

    /** Run a statement and return the affected row count. */
    public int execute(String sql, Object... params) {
        try (Connection connection = connect();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            bind(statement, params);
            return statement.executeUpdate();
        } catch (SQLException error) {
            throw new DatabaseException(
                    "database statement failed: " + error.getMessage(), error);
        }
    }

    /** Run a SELECT and return rows keyed by column label. */
    public List<Map<String, Object>> query(String sql, Object... params) {
        try (Connection connection = connect();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            bind(statement, params);
            List<Map<String, Object>> rows = new ArrayList<>();
            try (ResultSet result = statement.executeQuery()) {
                ResultSetMetaData meta = result.getMetaData();
                int columns = meta.getColumnCount();
                while (result.next()) {
                    Map<String, Object> row = new LinkedHashMap<>();
                    for (int i = 1; i <= columns; i++) {
                        row.put(meta.getColumnLabel(i), result.getObject(i));
                    }
                    rows.add(row);
                }
            }
            return rows;
        } catch (SQLException error) {
            throw new DatabaseException("database query failed: " + error.getMessage(), error);
        }
    }

    /** Split a simple SQL script on semicolons, skipping blanks. */
    public static List<String> statements(String script) {
        List<String> result = new ArrayList<>();
        for (String part : script.split(";")) {
            String cleaned = part.trim();
            if (!cleaned.isEmpty()) {
                result.add(cleaned);
            }
        }
        return result;
    }

    /** Run a SQL script statement by statement, committing each statement. */
    public void runScript(String script) {
        for (String statement : statements(script)) {
            execute(statement);
        }
    }

    /** Run work inside a transaction; rolls back and rethrows on failure. */
    public void inTransaction(ConnectionWork work) {
        try (Connection connection = connect()) {
            boolean autoCommit = connection.getAutoCommit();
            connection.setAutoCommit(false);
            try {
                work.run(connection);
                connection.commit();
            } catch (SQLException | RuntimeException error) {
                try {
                    connection.rollback();
                } catch (SQLException ignored) {
                    // keep the original failure
                }
                throw error;
            } finally {
                try {
                    connection.setAutoCommit(autoCommit);
                } catch (SQLException ignored) {
                    // connection is closing anyway
                }
            }
        } catch (SQLException error) {
            throw new DatabaseException(
                    "database statement failed: " + error.getMessage(), error);
        }
    }
}
