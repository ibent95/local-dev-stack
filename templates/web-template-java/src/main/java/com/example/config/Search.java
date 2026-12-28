package com.example.config;

import java.net.URI;
import java.net.URISyntaxException;
import java.util.Locale;

/** MEILISEARCH_* settings: optional full-text search. */
public record Search(String url, String masterKey, String index) {

    private static String validateUrl(String value) {
        if (value.chars().anyMatch(Character::isWhitespace)) {
            throw new Env.ConfigException(
                    "MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment");
        }
        URI uri;
        try {
            uri = new URI(value);
        } catch (URISyntaxException error) {
            throw new Env.ConfigException(
                    "MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment");
        }
        String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(Locale.ROOT);
        if ((!scheme.equals("http") && !scheme.equals("https"))
                || uri.getHost() == null
                || uri.getRawUserInfo() != null
                || uri.getRawQuery() != null
                || uri.getRawFragment() != null) {
            throw new Env.ConfigException(
                    "MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment");
        }
        String result = value;
        while (result.endsWith("/")) {
            result = result.substring(0, result.length() - 1);
        }
        return result;
    }

    /** Read MEILISEARCH_*; null when search is not configured. */
    public static Search fromEnvironment() {
        String rawUrl = Env.setting("MEILISEARCH_URL");
        String key = Env.setting("MEILISEARCH_MASTER_KEY");
        String index = Env.setting("MEILISEARCH_INDEX");
        if (rawUrl == null && key == null) {
            if (index != null) {
                throw new Env.ConfigException(
                        "MEILISEARCH_INDEX requires MEILISEARCH_URL and MEILISEARCH_MASTER_KEY");
            }
            return null;
        }
        if (rawUrl == null || key == null) {
            throw new Env.ConfigException(
                    "MEILISEARCH_URL and MEILISEARCH_MASTER_KEY must be set together");
        }
        String url = validateUrl(rawUrl);
        if (key.trim().isEmpty()) {
            throw new Env.ConfigException("MEILISEARCH_MASTER_KEY must not be blank");
        }
        index = index == null ? "documents" : index;
        if (!index.matches("[A-Za-z0-9_-]{1,64}")) {
            throw new Env.ConfigException(
                    "MEILISEARCH_INDEX must use 1-64 ASCII letters, digits, hyphens, or underscores");
        }
        return new Search(url, key, index);
    }
}
