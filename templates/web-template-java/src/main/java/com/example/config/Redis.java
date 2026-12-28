package com.example.config;

import java.net.URI;
import java.net.URISyntaxException;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.Locale;

/** REDIS_* settings: resolve an optional Redis URL. */
public record Redis(String url) {

    /** Resolve REDIS_*; null when disabled and not required by the cache. */
    public static Redis fromEnvironment(boolean requiredForCache) {
        if (!Env.booleanValue("REDIS_ENABLED", false) && !requiredForCache) {
            return null;
        }
        String raw = Env.setting("REDIS_URL");
        if (raw != null) {
            URI uri;
            try {
                uri = new URI(raw);
            } catch (URISyntaxException error) {
                throw new Env.ConfigException("REDIS_URL must be a redis:// or rediss:// URL");
            }
            String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(Locale.ROOT);
            if ((!scheme.equals("redis") && !scheme.equals("rediss")) || uri.getHost() == null) {
                throw new Env.ConfigException("REDIS_URL must be a redis:// or rediss:// URL");
            }
            if (uri.getRawUserInfo() != null && uri.getRawUserInfo().contains(":")
                    && uri.getRawUserInfo().startsWith(":")) {
                return new Redis(raw);
            }
            if (uri.getRawUserInfo() != null && !uri.getRawUserInfo().contains(":")) {
                throw new Env.ConfigException("REDIS_URL requires a password with its username");
            }
            return new Redis(raw);
        }
        String username = Env.setting("REDIS_USERNAME");
        String password = Env.setting("REDIS_PASSWORD");
        if (username != null && password == null) {
            throw new Env.ConfigException("REDIS_PASSWORD is required when REDIS_USERNAME is set");
        }
        String database = Env.setting("REDIS_DATABASE");
        database = database == null ? "0" : database;
        if (!database.matches("\\d+")) {
            throw new Env.ConfigException("REDIS_DATABASE must be a non-negative integer");
        }
        String host = Env.setting("REDIS_HOST");
        host = host == null ? "redis" : host;
        if (host.chars().anyMatch(ch -> ch == '/' || ch == '?' || ch == '#' || ch == '@'
                || ch == ' ')) {
            throw new Env.ConfigException("REDIS_HOST must be a valid hostname or IP address");
        }
        int port = Env.port("REDIS_PORT", 6379);
        StringBuilder auth = new StringBuilder();
        if (username != null && password != null) {
            auth.append(URLEncoder.encode(username, StandardCharsets.UTF_8))
                    .append(':')
                    .append(URLEncoder.encode(password, StandardCharsets.UTF_8))
                    .append('@');
        } else if (password != null) {
            auth.append(':').append(URLEncoder.encode(password, StandardCharsets.UTF_8)).append('@');
        }
        return new Redis("redis://" + auth + host + ":" + port + "/" + Integer.parseInt(database));
    }
}
