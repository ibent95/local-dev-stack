package com.example.config;

import java.net.URI;
import java.net.URISyntaxException;
import java.util.Arrays;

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
}
