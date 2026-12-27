package com.example.config;

import java.util.Locale;
import java.util.Set;

/** DB_* settings: choose the SQL driver and connection fields. */
public record Database(String driver, String database, String host, int port, String username,
        String password) {

    private static final Set<String> DRIVERS =
            Set.of("sqlite", "postgres", "postgresql", "mysql", "mariadb");

    private static String normalize(String value) {
        String lowered = value.trim().toLowerCase(Locale.ROOT);
        return lowered.equals("postgresql") ? "postgres" : lowered;
    }

    /** Read DB_DRIVER and the DB_* fields. SQLite at data/app.db is the default. */
    public static Database fromEnvironment() {
        String driver = Env.setting("DB_DRIVER");
        String legacy = Env.setting("DB_CONNECTION");
        String legacyUrl = Env.setting("DATABASE_URL");
        if (driver == null) {
            if (legacy != null) {
                throw new Env.ConfigException(
                        "DB_CONNECTION was renamed; set DB_DRIVER to its previous value");
            }
            if (legacyUrl != null) {
                throw new Env.ConfigException(
                        "DATABASE_URL is no longer supported; configure DB_DRIVER and DB_* instead");
            }
            driver = "sqlite";
        } else if (legacy != null && !normalize(driver).equals(normalize(legacy))) {
            throw new Env.ConfigException(
                    "DB_DRIVER and legacy DB_CONNECTION disagree; remove DB_CONNECTION");
        }

        driver = driver.trim().toLowerCase(Locale.ROOT);
        if (!DRIVERS.contains(driver)) {
            throw new Env.ConfigException(
                    "DB_DRIVER must be sqlite, postgres, postgresql, mysql, or mariadb");
        }
        if (driver.equals("sqlite")) {
            String database = Env.setting("DB_DATABASE");
            return new Database("sqlite", database == null ? "data/app.db" : database,
                    null, 0, null, null);
        }
        String defaultHost;
        int defaultPort;
        if (driver.equals("postgres") || driver.equals("postgresql")) {
            defaultHost = "postgres";
            defaultPort = 5432;
        } else if (driver.equals("mariadb")) {
            defaultHost = "mariadb";
            defaultPort = 3306;
        } else {
            defaultHost = "mysql";
            defaultPort = 3306;
        }
        String host = Env.setting("DB_HOST");
        String database = Env.setting("DB_DATABASE");
        String username = Env.setting("DB_USERNAME");
        return new Database(
                normalize(driver),
                database == null ? "app" : database,
                host == null ? defaultHost : host,
                Env.port("DB_PORT", defaultPort),
                username == null ? "app" : username,
                Env.setting("DB_PASSWORD"));
    }
}
