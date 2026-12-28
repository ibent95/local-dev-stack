package com.example.shared;

/** Object storage contract: relative key in, bytes out. */
public interface StorageBackend {

    /** Store bytes under key. */
    void put(String key, byte[] content, String contentType);

    /** Return the stored bytes; throws StorageException when missing. */
    byte[] get(String key);

    /** Delete key (idempotent). */
    void delete(String key);

    /** Store bytes with a default content type. */
    default void put(String key, byte[] content) {
        put(key, content, "application/octet-stream");
    }
}
