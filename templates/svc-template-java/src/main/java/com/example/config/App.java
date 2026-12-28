package com.example.config;

import java.util.Locale;
import java.util.Set;

/** Validated HTTP listener settings, read from the environment. */
public record App(String bindAddr, int port, String logLevel) {

    private static final Set<String> LOG_LEVELS =
            Set.of("error", "warn", "info", "debug", "trace");

    /** Read BIND_ADDR, PORT and LOG_LEVEL. */
    public static App fromEnvironment() {
        String level = Env.setting("LOG_LEVEL");
        level = level == null ? "info" : level.toLowerCase(Locale.ROOT);
        if (!LOG_LEVELS.contains(level)) {
            throw new Env.ConfigException(
                    "LOG_LEVEL must be error, warn, info, debug, or trace, got \"" + level + "\"");
        }
        return new App(Env.ipAddress("BIND_ADDR", "0.0.0.0"), Env.port("PORT", 8080), level);
    }
}
