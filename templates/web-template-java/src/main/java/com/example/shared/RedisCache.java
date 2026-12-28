package com.example.shared;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.HexFormat;
import java.util.Optional;

/** Cache stored in Redis; keys are hashed with the configured prefix. */
public final class RedisCache implements CacheBackend {

    private final RedisService redis;
    private final String prefix;

    public RedisCache(RedisService redis, String prefix) {
        this.redis = redis;
        this.prefix = prefix;
    }

    private String hash(String key) {
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            return HexFormat.of().formatHex(
                    digest.digest((prefix + ":" + key).getBytes(StandardCharsets.UTF_8)));
        } catch (NoSuchAlgorithmException error) {
            throw new IllegalStateException("SHA-256 is not available", error);
        }
    }

    @Override
    public Optional<byte[]> get(String key) {
        return Optional.ofNullable(redis.get(hash(key)));
    }

    @Override
    public void set(String key, byte[] value, Integer ttlSeconds) {
        if (ttlSeconds != null && ttlSeconds <= 0) {
            throw new IllegalArgumentException("ttl must be positive");
        }
        redis.set(hash(key), value, ttlSeconds);
    }

    @Override
    public void delete(String key) {
        redis.delete(hash(key));
    }

    @Override
    public boolean deleteIfValue(String key, byte[] value) {
        return redis.deleteIfValue(hash(key), value);
    }
}
