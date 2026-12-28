package com.example.shared;

import java.util.Optional;

/** Shared cache contract: bytes in, bytes out, optional TTL in seconds. */
public interface CacheBackend {

    /** Return the stored bytes, or empty when missing or expired. */
    Optional<byte[]> get(String key);

    /** Store bytes with an optional TTL in seconds. */
    void set(String key, byte[] value, Integer ttlSeconds);

    /** Delete a key (idempotent). */
    void delete(String key);

    /** Delete key only when its stored value equals value. */
    boolean deleteIfValue(String key, byte[] value);

    /** Store bytes without a TTL. */
    default void set(String key, byte[] value) {
        set(key, value, null);
    }
}
