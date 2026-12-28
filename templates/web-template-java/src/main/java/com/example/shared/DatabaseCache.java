package com.example.shared;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Arrays;
import java.util.Base64;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.Optional;

/**
 * Cache stored in the reserved lds_cache_entries table of the SQL database.
 * expires_at = 0 means the entry never expires.
 */
public final class DatabaseCache implements CacheBackend {

    private static final String TABLE = "lds_cache_entries";

    private final Database database;
    private final String prefix;

    public DatabaseCache(Database database, String prefix) {
        this.database = database;
        this.prefix = prefix;
        database.execute("CREATE TABLE IF NOT EXISTS " + TABLE + " ("
                + "cache_key VARCHAR(255) PRIMARY KEY, "
                + "cache_value TEXT NOT NULL, "
                + "expires_at BIGINT NOT NULL)");
    }

    private static String hash(String prefix, String key) {
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            return HexFormat.of().formatHex(
                    digest.digest((prefix + ":" + key).getBytes(StandardCharsets.UTF_8)));
        } catch (NoSuchAlgorithmException error) {
            throw new IllegalStateException("SHA-256 is not available", error);
        }
    }

    private static long nowSeconds() {
        return System.currentTimeMillis() / 1000L;
    }

    @Override
    public Optional<byte[]> get(String key) {
        String hashed = hash(prefix, key);
        List<Map<String, Object>> rows = database.query(
                "SELECT cache_value, expires_at FROM " + TABLE + " WHERE cache_key = ?", hashed);
        if (rows.isEmpty()) {
            return Optional.empty();
        }
        Map<String, Object> row = rows.get(0);
        Object expiresValue = row.get("expires_at");
        long expires = expiresValue instanceof Number number ? number.longValue() : 0L;
        if (expires > 0 && nowSeconds() >= expires) {
            database.execute("DELETE FROM " + TABLE + " WHERE cache_key = ?", hashed);
            return Optional.empty();
        }
        Object value = row.get("cache_value");
        if (!(value instanceof String text)) {
            return Optional.empty();
        }
        try {
            return Optional.ofNullable(Base64.getDecoder().decode(text));
        } catch (IllegalArgumentException error) {
            return Optional.empty();
        }
    }

    @Override
    public void set(String key, byte[] value, Integer ttlSeconds) {
        if (ttlSeconds != null && ttlSeconds <= 0) {
            throw new IllegalArgumentException("ttl must be positive");
        }
        String hashed = hash(prefix, key);
        String encoded = Base64.getEncoder().encodeToString(value);
        long expires = ttlSeconds == null ? 0L : nowSeconds() + ttlSeconds;
        if (database.driver().equals("mariadb")) {
            database.execute(
                    "INSERT INTO " + TABLE + " (cache_key, cache_value, expires_at) VALUES (?, ?, ?) "
                            + "ON DUPLICATE KEY UPDATE cache_value = VALUES(cache_value), "
                            + "expires_at = VALUES(expires_at)",
                    hashed, encoded, expires);
            return;
        }
        database.execute(
                "INSERT INTO " + TABLE + " (cache_key, cache_value, expires_at) VALUES (?, ?, ?) "
                        + "ON CONFLICT (cache_key) DO UPDATE SET "
                        + "cache_value = excluded.cache_value, expires_at = excluded.expires_at",
                hashed, encoded, expires);
    }

    @Override
    public void delete(String key) {
        database.execute(
                "DELETE FROM " + TABLE + " WHERE cache_key = ?", hash(prefix, key));
    }

    @Override
    public boolean deleteIfValue(String key, byte[] value) {
        Optional<byte[]> current = get(key);
        if (current.isEmpty() || !Arrays.equals(current.get(), value)) {
            return false;
        }
        int deleted = database.execute(
                "DELETE FROM " + TABLE + " WHERE cache_key = ? AND cache_value = ?",
                hash(prefix, key), Base64.getEncoder().encodeToString(value));
        return deleted > 0;
    }
}
