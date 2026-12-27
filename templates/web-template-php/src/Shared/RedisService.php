<?php

declare(strict_types=1);

namespace App\Shared;

/** Thin Redis client wrapper over the phpredis extension. */
final class RedisService
{
    private \Redis $redis;

    /**
     * Connect to a redis:// or rediss:// URL and verify the connection.
     * Throws RedisError when the extension is missing or the server does not answer.
     */
    public function __construct(string $url)
    {
        if (!class_exists(\Redis::class)) {
            throw new RedisError('Redis support requires the phpredis extension');
        }
        $parsed = parse_url($url);
        if (
            $parsed === false ||
            !in_array($parsed['scheme'] ?? '', ['redis', 'rediss'], true) ||
            empty($parsed['host'])
        ) {
            throw new RedisError('REDIS_URL must be a redis:// or rediss:// URL');
        }
        $host = (string) $parsed['host'];
        $port = (int) ($parsed['port'] ?? 6379);
        $path = trim((string) ($parsed['path'] ?? ''), '/');
        if ($path !== '' && !ctype_digit($path)) {
            throw new RedisError('Redis database must be a non-negative integer');
        }
        $database = $path === '' ? 0 : (int) $path;
        $username = isset($parsed['user']) ? rawurldecode((string) $parsed['user']) : '';
        $password = isset($parsed['pass']) ? rawurldecode((string) $parsed['pass']) : null;
        $scheme = (string) $parsed['scheme'];

        $redis = new \Redis();
        try {
            $context = null;
            if ($scheme === 'rediss') {
                $context = [
                    'ssl' => [
                        'verify_peer' => true,
                        'verify_peer_name' => true,
                        'peer_name' => $host,
                    ],
                ];
            }
            if (!$redis->connect($host, $port, 5.0, null, 0, 5.0, $context)) {
                throw new RedisError('Redis connection failed');
            }
            if ($password !== null) {
                $authenticated = $username !== ''
                    ? $redis->auth([$username, $password])
                    : $redis->auth($password);
                if ($authenticated !== true) {
                    throw new RedisError('Redis authentication failed');
                }
            }
            if ($database > 0 && !$redis->select($database)) {
                throw new RedisError('Redis database selection failed');
            }
            if ($redis->ping() !== true && $redis->ping() !== '+PONG') {
                throw new RedisError('Redis ping failed');
            }
        } catch (RedisError $error) {
            throw $error;
        } catch (\Throwable $error) {
            throw new RedisError('Redis connection failed: ' . $error->getMessage());
        }
        $this->redis = $redis;
    }

    /** Raw phpredis client for commands not wrapped here. */
    public function client(): \Redis
    {
        return $this->redis;
    }

    private function guard(callable $operation, string $action): mixed
    {
        try {
            return $operation();
        } catch (\Throwable $error) {
            throw new RedisError('Redis ' . $action . ' failed: ' . $error->getMessage());
        }
    }

    /** Return the stored bytes, or null when the key is missing. */
    public function get(string $key): ?string
    {
        $value = $this->guard(fn () => $this->redis->get($key), 'read');
        return $value === false ? null : (string) $value;
    }

    /** Store bytes with an optional TTL in seconds. */
    public function set(string $key, string $value, ?int $ttlSeconds = null): void
    {
        if ($ttlSeconds !== null && $ttlSeconds <= 0) {
            throw new \InvalidArgumentException('ttl must be positive');
        }
        $this->guard(function () use ($key, $value, $ttlSeconds): void {
            $ok = $ttlSeconds === null
                ? $this->redis->set($key, $value)
                : $this->redis->setex($key, $ttlSeconds, $value);
            if ($ok !== true) {
                throw new \RuntimeException('write was not acknowledged');
            }
        }, 'write');
    }

    /** Delete a key. */
    public function delete(string $key): void
    {
        $this->guard(function () use ($key): void {
            $this->redis->del($key);
        }, 'delete');
    }

    /** Delete key only when its stored value equals value. */
    public function deleteIfValue(string $key, string $value): bool
    {
        $deleted = $this->guard(
            fn () => $this->redis->eval(
                "if redis.call('GET', KEYS[1]) == ARGV[1] then return redis.call('DEL', KEYS[1]) else return 0 end",
                [$key, $value],
                1
            ),
            'delete'
        );
        return (int) $deleted > 0;
    }
}
