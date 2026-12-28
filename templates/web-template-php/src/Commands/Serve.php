<?php

declare(strict_types=1);

namespace App\Commands;

use App\Config\App as AppConfig;
use App\Config\Auth as AuthConfig;
use App\Config\Cache as CacheConfig;
use App\Config\Database as DatabaseConfig;
use App\Config\Keycloak as KeycloakConfig;
use App\Config\Ldap as LdapConfig;
use App\Config\RateLimit as RateLimitConfig;
use App\Config\Redis as RedisConfig;
use App\Config\Search as SearchConfig;
use App\Config\Storage as StorageConfig;
use App\Shared\Paths;
use App\Shared\Utility;

/**
 * Start the PHP built-in web server for local CLI use (serve).
 * In Docker, nginx + PHP-FPM serve public/index.php instead.
 */
final class Serve
{
    private function __construct()
    {
    }

    public static function run(): void
    {
        $app = AppConfig::load();
        DatabaseConfig::load();
        $cache = CacheConfig::load();
        RedisConfig::load($cache->driver === 'redis');
        StorageConfig::load();
        LdapConfig::load();
        SearchConfig::load();
        if (AuthConfig::load()->enabled) {
            KeycloakConfig::load();
        }
        $throttle = RateLimitConfig::load();
        Utility::configure($app->logLevel);
        Utility::get()->log()->info(sprintf(
            'write rate limit: %d requests per %ds (trusted hops: %d)',
            $throttle->requests,
            $throttle->windowSeconds,
            $throttle->trustedHops
        ));
        $root = Paths::root();
        Utility::get()->log()->info(sprintf(
            'built-in server listening on %s (APP_ENV=%s, debug=%s)',
            $app->address(),
            $app->environment,
            $app->debug ? 'true' : 'false'
        ));
        $command = escapeshellarg(PHP_BINARY)
            . ' -S ' . escapeshellarg($app->address())
            . ' -t ' . escapeshellarg($root . '/public')
            . ' ' . escapeshellarg($root . '/public/index.php');
        passthru($command, $exitCode);
        if ($exitCode !== 0) {
            throw new \RuntimeException('built-in server exited with code ' . $exitCode);
        }
    }
}
