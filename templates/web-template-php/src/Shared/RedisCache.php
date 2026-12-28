<?php

declare(strict_types=1);

namespace App\Shared;

/** Cache stored in Redis; keys are hashed with the configured prefix. */
final class RedisCache implements CacheBackend
{
    public function __construct(
        private readonly RedisService $redis,
        private readonly string $prefix,
    ) {
    }

    private function hash(string $key): string
    {
        return hash('sha256', $this->prefix . ':' . $key);
    }

    public function get(string $key): ?string
    {
        return $this->redis->get($this->hash($key));
    }

    public function set(string $key, string $value, ?int $ttlSeconds = null): void
    {
        if ($ttlSeconds !== null && $ttlSeconds <= 0) {
            throw new \InvalidArgumentException('ttl must be positive');
        }
        $this->redis->set($this->hash($key), $value, $ttlSeconds);
    }

    public function delete(string $key): void
    {
        $this->redis->delete($this->hash($key));
    }

    public function deleteIfValue(string $key, string $value): bool
    {
        return $this->redis->deleteIfValue($this->hash($key), $value);
    }
}
