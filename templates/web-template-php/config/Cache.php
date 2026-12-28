<?php

declare(strict_types=1);

namespace App\Config;

/** CACHE_* settings: choose the cache backend. */
final class Cache
{
    public function __construct(
        public readonly string $driver,
        public readonly string $root,
        public readonly string $prefix,
    ) {
    }

    /** Read CACHE_DRIVER, CACHE_ROOT and CACHE_PREFIX. */
    public static function load(): self
    {
        $driver = strtolower(Env::setting('CACHE_DRIVER') ?? 'file');
        if (!in_array($driver, ['file', 'database', 'redis'], true)) {
            throw new ConfigException('CACHE_DRIVER must be file, database, or redis');
        }
        return new self(
            driver: $driver,
            root: Env::setting('CACHE_ROOT') ?? 'data/cache',
            prefix: Env::setting('CACHE_PREFIX') ?? 'web-template-php',
        );
    }
}
