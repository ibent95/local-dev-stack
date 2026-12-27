<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Config\Cache as CacheConfig;
use App\Shared\CacheBackend;
use App\Shared\Database;
use App\Shared\DatabaseCache;
use App\Shared\FileCache;
use App\Shared\RedisCache;
use App\Shared\RedisService;

/** Build the shared cache backend: file, database or Redis. */
final class Cache
{
    private function __construct()
    {
    }

    public static function create(
        CacheConfig $config,
        Database $database,
        ?RedisService $redis,
    ): CacheBackend {
        return match ($config->driver) {
            'file' => new FileCache($config->root, $config->prefix),
            'database' => new DatabaseCache($database, $config->prefix),
            'redis' => new RedisCache($redis ?? throw new \RuntimeException('Redis cache requires REDIS_ENABLED=true or REDIS_URL'), $config->prefix),
            default => throw new \RuntimeException('unsupported cache driver'),
        };
    }
}
