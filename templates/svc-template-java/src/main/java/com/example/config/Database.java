package com.example.config;

/**
 * The optional DATABASE_URL. The template ships no database driver, so this
 * class only validates the value; connect from bootstrap/.
 */
public final class Database {

    private static final String[] SCHEMES =
            {"postgres", "postgresql", "mysql", "mariadb", "mongodb"};

    private Database() {
    }

    /** Return the configured URL, or null when unset. */
    public static String fromEnvironment() {
        return Env.url("DATABASE_URL", SCHEMES);
    }
}
