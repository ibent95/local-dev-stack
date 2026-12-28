package com.example.shared;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

/** Local filesystem object storage under STORAGE_ROOT. */
public final class LocalStorage implements StorageBackend {

    private final Path root;

    public LocalStorage(String root) {
        this.root = Path.of(root).toAbsolutePath().normalize();
    }

    private static void validateKey(String key) {
        if (key == null || key.isEmpty() || key.getBytes(java.nio.charset.StandardCharsets.UTF_8).length > 1024) {
            throw new StorageException("object key must be 1 to 1024 bytes");
        }
        if (key.startsWith("/") || key.contains("\\")
                || key.chars().anyMatch(ch -> ch < 0x20 || ch == 0x7f)) {
            throw new StorageException(
                    "object key must be a relative name without control characters");
        }
        for (String segment : key.split("/", -1)) {
            if (segment.isEmpty() || segment.equals(".") || segment.equals("..")) {
                throw new StorageException("object key must not contain empty, \".\", or \"..\" segments");
            }
        }
    }

    private Path path(String key) {
        validateKey(key);
        return root.resolve(key).normalize();
    }

    @Override
    public void put(String key, byte[] content, String contentType) {
        Path file = path(key);
        Path directory = file.getParent();
        try {
            Files.createDirectories(directory);
            Path temporary = Files.createTempFile(directory, ".tmp-", "");
            try {
                Files.write(temporary, content);
                Files.move(temporary, file, StandardCopyOption.REPLACE_EXISTING,
                        StandardCopyOption.ATOMIC_MOVE);
            } finally {
                Files.deleteIfExists(temporary);
            }
        } catch (IOException error) {
            throw new StorageException("cannot write storage file: " + error.getMessage(), error);
        }
    }

    @Override
    public byte[] get(String key) {
        Path file = path(key);
        if (!Files.isRegularFile(file)) {
            throw new StorageException("object not found: " + key);
        }
        try {
            return Files.readAllBytes(file);
        } catch (IOException error) {
            throw new StorageException("cannot read storage file: " + error.getMessage(), error);
        }
    }

    @Override
    public void delete(String key) {
        try {
            Files.deleteIfExists(path(key));
        } catch (IOException error) {
            throw new StorageException("cannot delete storage file: " + error.getMessage(), error);
        }
    }
}
