package com.example.shared;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Base64;
import java.util.HexFormat;
import java.util.Optional;

/** Cache stored as one JSON file per key under root. */
public final class FileCache implements CacheBackend {

    private final Path root;
    private final String prefix;

    public FileCache(String root, String prefix) {
        this.root = Path.of(root).toAbsolutePath().normalize();
        this.prefix = prefix;
        try {
            Files.createDirectories(this.root);
        } catch (IOException error) {
            throw new CacheException("cannot create cache directory: " + this.root, error);
        }
    }

    private static String hash(String prefix, String key) {
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            byte[] bytes = digest.digest((prefix + ":" + key).getBytes(StandardCharsets.UTF_8));
            return HexFormat.of().formatHex(bytes);
        } catch (NoSuchAlgorithmException error) {
            throw new IllegalStateException("SHA-256 is not available", error);
        }
    }

    private Path path(String key) {
        String digest = hash(prefix, key);
        return root.resolve(digest.substring(0, 2)).resolve(digest.substring(2));
    }

    @Override
    public Optional<byte[]> get(String key) {
        Path file = path(key);
        if (!Files.isRegularFile(file)) {
            return Optional.empty();
        }
        try {
            JsonElement parsed = JsonParser.parseString(Files.readString(file, StandardCharsets.UTF_8));
            if (!parsed.isJsonObject()) {
                return Optional.empty();
            }
            JsonObject object = parsed.getAsJsonObject();
            JsonElement expiresElement = object.get("expires");
            if (expiresElement != null && !expiresElement.isJsonNull()) {
                if (System.currentTimeMillis() / 1000.0 >= expiresElement.getAsDouble()) {
                    Files.deleteIfExists(file);
                    return Optional.empty();
                }
            }
            JsonElement valueElement = object.get("value");
            if (valueElement == null || !valueElement.isJsonPrimitive()) {
                return Optional.empty();
            }
            return Optional.ofNullable(Base64.getDecoder().decode(valueElement.getAsString()));
        } catch (IOException | RuntimeException error) {
            return Optional.empty();
        }
    }

    @Override
    public void set(String key, byte[] value, Integer ttlSeconds) {
        if (ttlSeconds != null && ttlSeconds <= 0) {
            throw new IllegalArgumentException("ttl must be positive");
        }
        Path file = path(key);
        Path directory = file.getParent();
        try {
            Files.createDirectories(directory);
            JsonObject payload = new JsonObject();
            payload.addProperty("value", Base64.getEncoder().encodeToString(value));
            if (ttlSeconds == null) {
                payload.add("expires", com.google.gson.JsonNull.INSTANCE);
            } else {
                payload.addProperty("expires", System.currentTimeMillis() / 1000.0 + ttlSeconds);
            }
            Path temporary = Files.createTempFile(directory, ".tmp-", "");
            try {
                Files.writeString(temporary, payload.toString(), StandardCharsets.UTF_8);
                Files.move(temporary, file, StandardCopyOption.REPLACE_EXISTING,
                        StandardCopyOption.ATOMIC_MOVE);
            } finally {
                Files.deleteIfExists(temporary);
            }
        } catch (IOException error) {
            throw new CacheException("cannot write cache entry: " + error.getMessage(), error);
        }
    }

    @Override
    public void delete(String key) {
        try {
            Files.deleteIfExists(path(key));
        } catch (IOException error) {
            throw new CacheException("cannot delete cache entry: " + error.getMessage(), error);
        }
    }

    @Override
    public boolean deleteIfValue(String key, byte[] value) {
        Optional<byte[]> current = get(key);
        if (current.isEmpty() || !java.util.Arrays.equals(current.get(), value)) {
            return false;
        }
        delete(key);
        return true;
    }
}
