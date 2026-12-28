<?php

declare(strict_types=1);

namespace App\Shared;

/** Local filesystem object storage under STORAGE_ROOT. */
final class LocalStorage implements StorageBackend
{
    private readonly string $root;

    public function __construct(string $root)
    {
        $this->root = rtrim(Paths::resolve($root), '/\\');
    }

    private static function validateKey(string $key): void
    {
        if ($key === '' || strlen($key) > 1024) {
            throw new StorageError('object key must be 1 to 1024 bytes');
        }
        if (str_starts_with($key, '/') || str_contains($key, '\\') || preg_match('/[\x00-\x1f\x7f]/', $key) === 1) {
            throw new StorageError('object key must be a relative name without control characters');
        }
        foreach (explode('/', $key) as $segment) {
            if ($segment === '' || $segment === '.' || $segment === '..') {
                throw new StorageError('object key must not contain empty, ".", or ".." segments');
            }
        }
    }

    private function path(string $key): string
    {
        self::validateKey($key);
        return $this->root . '/' . $key;
    }

    public function put(string $key, string $content, string $contentType = 'application/octet-stream'): void
    {
        $path = $this->path($key);
        $dir = dirname($path);
        if (!is_dir($dir) && !@mkdir($dir, 0775, true) && !is_dir($dir)) {
            throw new StorageError('cannot create storage directory: ' . $dir);
        }
        $temporary = tempnam($dir, '.tmp-');
        if ($temporary === false) {
            throw new StorageError('cannot create storage file in ' . $dir);
        }
        try {
            if (file_put_contents($temporary, $content) === false) {
                throw new StorageError('cannot write storage file');
            }
            if (!@rename($temporary, $path)) {
                throw new StorageError('cannot replace storage file');
            }
        } finally {
            if (is_file($temporary)) {
                @unlink($temporary);
            }
        }
    }

    public function get(string $key): string
    {
        $path = $this->path($key);
        if (!is_file($path)) {
            throw new StorageError('object not found: ' . $key);
        }
        $content = @file_get_contents($path);
        if ($content === false) {
            throw new StorageError('cannot read storage file: ' . $key);
        }
        return $content;
    }

    public function delete(string $key): void
    {
        $path = $this->path($key);
        if (is_file($path) && !@unlink($path)) {
            throw new StorageError('cannot delete storage file: ' . $key);
        }
    }
}
