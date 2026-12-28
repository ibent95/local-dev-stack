<?php

declare(strict_types=1);

namespace App\Config;

/** REDIS_* settings: resolve an optional Redis URL. */
final class Redis
{
    public function __construct(public readonly string $url)
    {
    }

    /** Resolve REDIS_*; null when disabled and not required by the cache. */
    public static function load(bool $requiredForCache = false): ?self
    {
        $enabled = Env::boolean(Env::setting('REDIS_ENABLED'), 'REDIS_ENABLED', false);
        if (!$enabled && !$requiredForCache) {
            return null;
        }
        $raw = Env::setting('REDIS_URL');
        if ($raw !== null) {
            $parsed = parse_url($raw);
            if (
                $parsed === false ||
                !in_array($parsed['scheme'] ?? '', ['redis', 'rediss'], true) ||
                empty($parsed['host'])
            ) {
                throw new ConfigException('REDIS_URL must be a redis:// or rediss:// URL');
            }
            if (isset($parsed['user']) && $parsed['user'] !== '' && !isset($parsed['pass'])) {
                throw new ConfigException('REDIS_URL requires a password with its username');
            }
            return new self($raw);
        }
        $username = Env::setting('REDIS_USERNAME');
        $password = Env::setting('REDIS_PASSWORD');
        if ($username !== null && $password === null) {
            throw new ConfigException('REDIS_PASSWORD is required when REDIS_USERNAME is set');
        }
        $database = Env::setting('REDIS_DATABASE') ?? '0';
        if (!ctype_digit($database)) {
            throw new ConfigException('REDIS_DATABASE must be a non-negative integer');
        }
        $host = Env::setting('REDIS_HOST') ?? 'redis';
        if (strpbrk($host, '/?#@ ') !== false) {
            throw new ConfigException('REDIS_HOST must be a valid hostname or IP address');
        }
        $port = Env::port('REDIS_PORT', 6379);
        $auth = '';
        if ($username !== null && $password !== null) {
            $auth = rawurlencode($username) . ':' . rawurlencode($password) . '@';
        } elseif ($password !== null) {
            $auth = ':' . rawurlencode($password) . '@';
        }
        return new self('redis://' . $auth . $host . ':' . $port . '/' . (int) $database);
    }
}
