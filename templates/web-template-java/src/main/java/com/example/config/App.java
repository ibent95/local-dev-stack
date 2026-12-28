package com.example.config;

import java.net.InetAddress;
import java.util.Locale;

/** Validated HTTP listener settings, APP_ENV, APP_DEBUG and log level. */
public record App(String environment, boolean debug, String bindAddr, int port, String logLevel,
        String hostname) {

    /** Parse APP_ENV; unset means production. */
    public static String parseEnvironment(String value) {
        if (value == null || value.isBlank()) {
            return "production";
        }
        String lowered = value.trim().toLowerCase(Locale.ROOT);
        return switch (lowered) {
            case "develop", "development", "dev", "local" -> "develop";
            case "staging", "stage" -> "staging";
            case "production", "prod" -> "production";
            default -> throw new Env.ConfigException(
                    "APP_ENV must be develop, staging or production, got \"" + value + "\"");
        };
    }

    /** Read BIND_ADDR, PORT, APP_ENV, APP_DEBUG, LOG_LEVEL and HOSTNAME. */
    public static App fromEnvironment() {
        String environment = parseEnvironment(Env.setting("APP_ENV"));
        boolean debug = Env.booleanValue("APP_DEBUG", environment.equals("develop"));
        String level = Env.setting("LOG_LEVEL");
        level = level == null
                ? (environment.equals("develop") ? "debug" : "info")
                : level.toLowerCase(Locale.ROOT);
        if (!java.util.Set.of("error", "warn", "info", "debug", "trace").contains(level)) {
            throw new Env.ConfigException(
                    "LOG_LEVEL must be error, warn, info, debug, or trace, got \"" + level + "\"");
        }
        String host = Env.setting("HOSTNAME");
        if (host == null) {
            try {
                host = InetAddress.getLocalHost().getHostName();
            } catch (Exception error) {
                host = "unknown";
            }
        }
        return new App(
                environment,
                debug,
                Env.ipAddress("BIND_ADDR", "0.0.0.0"),
                Env.port("PORT", 8080),
                level,
                host);
    }

    public String address() {
        return bindAddr + ":" + port;
    }
}
