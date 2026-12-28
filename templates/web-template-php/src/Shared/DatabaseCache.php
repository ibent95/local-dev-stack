<?php

declare(strict_types=1);

namespace App\Shared;

/** Cache stored in the reserved lds_cache_entries table of the SQL database. */
final class DatabaseCache implements CacheBackend
{
    private const TABLE = 'lds_cache_entries';

    public function __construct(
        private readonly Database $database,
        private readonly string $prefix,
    ) {
        $this->ensureTable();
    }

    private function ensureTable(): void
    {
        $this->database->execute(
            'CREATE TABLE IF NOT EXISTS ' . self::TABLE . ' ('
            . 'cache_key VARCHAR(255) PRIMARY KEY, '
            . 'cache_value TEXT NOT NULL, '
            . 'expires_at BIGINT NULL)'
        );
    }

    private function hash(string $key): string
    {
        return hash('sha256', $this->prefix . ':' . $key);
    }

    private function now(): int
    {
        return time();
    }

    public function get(string $key): ?string
    {
        $rows = $this->database->query(
            'SELECT cache_value, expires_at FROM ' . self::TABLE . ' WHERE cache_key = ?',
            [$this->hash($key)]
        );
        if ($rows === []) {
            return null;
        }
        $row = $rows[0];
        $expires = $row['expires_at'] ?? null;
        if ($expires !== null && $this->now() >= (int) $expires) {
            $this->database->execute(
                'DELETE FROM ' . self::TABLE . ' WHERE cache_key = ?',
                [$this->hash($key)]
            );
            return null;
        }
        $value = base64_decode((string) $row['cache_value'], true);
        return $value === false ? null : $value;
    }

    public function set(string $key, string $value, ?int $ttlSeconds = null): void
    {
        if ($ttlSeconds !== null && $ttlSeconds <= 0) {
            throw new \InvalidArgumentException('ttl must be positive');
        }
        $hashed = $this->hash($key);
        $encoded = base64_encode($value);
        $expires = $ttlSeconds === null ? null : $this->now() + $ttlSeconds;
        if ($this->database->driver() === 'mysql') {
            $this->database->execute(
                'INSERT INTO ' . self::TABLE . ' (cache_key, cache_value, expires_at) VALUES (?, ?, ?) '
                . 'ON DUPLICATE KEY UPDATE cache_value = VALUES(cache_value), expires_at = VALUES(expires_at)',
                [$hashed, $encoded, $expires]
            );
            return;
        }
        $this->database->execute(
            'INSERT INTO ' . self::TABLE . ' (cache_key, cache_value, expires_at) VALUES (?, ?, ?) '
            . 'ON CONFLICT (cache_key) DO UPDATE SET cache_value = excluded.cache_value, expires_at = excluded.expires_at',
            [$hashed, $encoded, $expires]
        );
    }

    public function delete(string $key): void
    {
        $this->database->execute(
            'DELETE FROM ' . self::TABLE . ' WHERE cache_key = ?',
            [$this->hash($key)]
        );
    }

    public function deleteIfValue(string $key, string $value): bool
    {
        $current = $this->get($key);
        if ($current === null || $current !== $value) {
            return false;
        }
        $deleted = $this->database->execute(
            'DELETE FROM ' . self::TABLE . ' WHERE cache_key = ? AND cache_value = ?',
            [$this->hash($key), base64_encode($value)]
        );
        return $deleted > 0;
    }
}
