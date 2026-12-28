<?php

declare(strict_types=1);

namespace App\Shared;

/** Cache stored as one JSON file per key under root. */
final class FileCache implements CacheBackend
{
    private readonly string $root;

    public function __construct(string $root, private readonly string $prefix)
    {
        $root = rtrim(Paths::resolve($root), '/\\');
        if (!is_dir($root) && !@mkdir($root, 0775, true) && !is_dir($root)) {
            throw new \RuntimeException('cannot create cache directory: ' . $root);
        }
        $this->root = $root;
    }

    private function path(string $key): string
    {
        $digest = hash('sha256', $this->prefix . ':' . $key);
        return $this->root . '/' . substr($digest, 0, 2) . '/' . substr($digest, 2);
    }

    public function get(string $key): ?string
    {
        $path = $this->path($key);
        if (!is_file($path)) {
            return null;
        }
        $raw = @file_get_contents($path);
        if ($raw === false) {
            return null;
        }
        $decoded = json_decode($raw, true);
        if (!is_array($decoded)) {
            return null;
        }
        $expires = $decoded['expires'] ?? null;
        if ($expires !== null && microtime(true) >= (float) $expires) {
            @unlink($path);
            return null;
        }
        if (!isset($decoded['value']) || !is_string($decoded['value'])) {
            return null;
        }
        $value = base64_decode($decoded['value'], true);
        return $value === false ? null : $value;
    }

    public function set(string $key, string $value, ?int $ttlSeconds = null): void
    {
        if ($ttlSeconds !== null && $ttlSeconds <= 0) {
            throw new \InvalidArgumentException('ttl must be positive');
        }
        $path = $this->path($key);
        $dir = dirname($path);
        if (!is_dir($dir) && !@mkdir($dir, 0775, true) && !is_dir($dir)) {
            throw new \RuntimeException('cannot create cache directory: ' . $dir);
        }
        $payload = [
            'value' => base64_encode($value),
            'expires' => $ttlSeconds === null ? null : microtime(true) + $ttlSeconds,
        ];
        $temporary = tempnam($dir, '.tmp-');
        if ($temporary === false) {
            throw new \RuntimeException('cannot create cache file in ' . $dir);
        }
        try {
            if (file_put_contents($temporary, (string) json_encode($payload)) === false) {
                throw new \RuntimeException('cannot write cache file');
            }
            if (!@rename($temporary, $path)) {
                throw new \RuntimeException('cannot replace cache file');
            }
        } finally {
            if (is_file($temporary)) {
                @unlink($temporary);
            }
        }
    }

    public function delete(string $key): void
    {
        $path = $this->path($key);
        if (is_file($path)) {
            @unlink($path);
        }
    }

    public function deleteIfValue(string $key, string $value): bool
    {
        $current = $this->get($key);
        if ($current === null || $current !== $value) {
            return false;
        }
        $this->delete($key);
        return true;
    }
}
