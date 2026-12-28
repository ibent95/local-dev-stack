<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Config\Redis as RedisConfig;
use App\Shared\RedisService;

/** Build the optional Redis service (connects and pings when configured). */
final class Redis
{
    private function __construct()
    {
    }

    public static function create(?RedisConfig $config): ?RedisService
    {
        if ($config === null) {
            return null;
        }
        return new RedisService($config->url);
    }
}
