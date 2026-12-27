package com.example.config;

import java.net.URI;
import java.net.URISyntaxException;
import java.util.Arrays;
import java.util.Locale;

/**
 * Shared environment readers and validators. Every method throws
 * ConfigException with the variable name, so a bad value stops the deployment
 * at startup instead of failing later.
 */
public final class Env {

    private Env() {
    }

    /** An environment variable has an invalid value. */
    public static final class ConfigException extends IllegalStateException {

        public ConfigException(String message) {
            super(message);
        }
    }

    /** Return {@code name} trimmed, or null when unset or empty. */
    public static String setting(String name) {
        String value = System.getenv(name);
        if (value == null) {
            return null;
        }
        value = value.trim();
        return value.isEmpty() ? null : value;
    }

    /** Read a true/false (or 1/0) value, falling back when unset. */
    public static boolean booleanValue(String name, boolean fallback) {
        String value = setting(name);
        if (value == null) {
            return fallback;
        }
        String lowered = value.toLowerCase(Locale.ROOT);
        if (lowered.equals("true") || lowered.equals("1")) {
            return true;
        }
        if (lowered.equals("false") || lowered.equals("0")) {
            return false;
        }
        throw new ConfigException(name + " must be true or false");
    }

    /** Read {@code name} as a TCP port. */
    public static int port(String name, int fallback) {
        String value = setting(name);
        if (value == null) {
            return fallback;
        }
        try {
            int port = Integer.parseInt(value);
            if (port >= 1 && port <= 65535) {
                return port;
            }
        } catch (NumberFormatException ignored) {
            // reported below
        }
        throw new ConfigException(
                name + " must be a port from 1 to 65535, got \"" + value + "\"");
    }

    /** Read {@code name} as an IPv4/IPv6 address. */
    public static String ipAddress(String name, String fallback) {
        String value = setting(name);
        if (value == null) {
            return fallback;
        }
        String[] parts = value.split("\\.", -1);
        if (parts.length == 4) {
            boolean valid = true;
            for (String part : parts) {
                try {
                    int octet = Integer.parseInt(part);
                    valid &= octet >= 0 && octet <= 255;
                } catch (NumberFormatException error) {
                    valid = false;
                }
            }
            if (valid) {
                return value;
            }
        }
        if (value.contains(":")) {
            return value;
        }
        throw new ConfigException(name + " must be a valid IP address, got \"" + value + "\"");
    }

    /** Read {@code name} as a URL with one of {@code schemes}; null when unset. */
    public static String url(String name, String... schemes) {
        String value = setting(name);
        if (value == null) {
            return null;
        }
        URI uri;
        try {
            uri = new URI(value);
        } catch (URISyntaxException error) {
            throw new ConfigException(name + " is not a valid URL");
        }
        if (uri.getScheme() == null || uri.getHost() == null) {
            throw new ConfigException(name + " is not a valid URL");
        }
        for (String scheme : schemes) {
            if (scheme.equals(uri.getScheme())) {
                return value;
            }
        }
        throw new ConfigException(
                name + " must use one of: " + String.join(", ", Arrays.asList(schemes)));
    }

    /** Read {@code name} as a whole number of at least {@code minimum}. */
    public static int wholeNumber(String name, int fallback, int minimum) {
        String value = setting(name);
        if (value == null) {
            return fallback;
        }
        try {
            int number = Integer.parseInt(value);
            if (number >= minimum) {
                return number;
            }
        } catch (NumberFormatException ignored) {
            // reported below
        }
        if (minimum > 0) {
            throw new ConfigException(
                    name + " must be a whole number of at least " + minimum);
        }
        throw new ConfigException(name + " must be a non-negative whole number");
    }
}
