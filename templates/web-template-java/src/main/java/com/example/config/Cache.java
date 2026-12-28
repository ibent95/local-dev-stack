package com.example.config;

import java.util.Locale;
import java.util.Set;

/** CACHE_* settings: choose the cache backend. */
public record Cache(String driver, String root, String prefix) {

    private static final Set<String> DRIVERS = Set.of("file", "database", "redis");

    /** Read CACHE_DRIVER, CACHE_ROOT and CACHE_PREFIX. */
    public static Cache fromEnvironment() {
        String driver = Env.setting("CACHE_DRIVER");
        driver = driver == null ? "file" : driver.toLowerCase(Locale.ROOT);
        if (!DRIVERS.contains(driver)) {
            throw new Env.ConfigException("CACHE_DRIVER must be file, database, or redis");
        }
        String root = Env.setting("CACHE_ROOT");
        String prefix = Env.setting("CACHE_PREFIX");
        return new Cache(driver, root == null ? "data/cache" : root,
                prefix == null ? "web-template-java" : prefix);
    }
}
