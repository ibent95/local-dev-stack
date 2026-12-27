<?php

declare(strict_types=1);

namespace App\Bootstrap;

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
use App\Middlewares\Metrics as MetricsMiddleware;
use App\Middlewares\RateLimit as RateLimitMiddleware;
use App\Shared\CacheBackend;
use App\Shared\Database as SqlDatabase;
use App\Shared\KeycloakService;
use App\Shared\LdapService;
use App\Shared\RateLimiter;
use App\Shared\RedisService;
use App\Shared\Request;
use App\Shared\Response;
use App\Shared\SearchService;
use App\Shared\StorageBackend;
use App\Shared\Utility;

/**
 * Composition root for one web request: load config, build services, dispatch.
 * PHP-FPM is shared-nothing, so bootstrap runs once per request.
 */
final class Kernel
{
    private function __construct(
        public readonly AppConfig $app,
        public readonly SqlDatabase $database,
        public readonly CacheBackend $cache,
        public readonly ?RedisService $redis,
        public readonly StorageBackend $storage,
        public readonly ?LdapService $ldap,
        public readonly ?SearchService $search,
        public readonly ?KeycloakService $keycloak,
        public readonly RateLimiter $limiter,
        public readonly string $hostname,
        private readonly string $page,
    ) {
    }

    /** Validate configuration, connect required services and load the page. */
    public static function boot(): self
    {
        $app = AppConfig::load();
        Utility::configure($app->logLevel);

        $database = Database::create(DatabaseConfig::load());

        $cacheConfig = CacheConfig::load();
        $redis = Redis::create(RedisConfig::load($cacheConfig->driver === 'redis'));
        $cache = Cache::create($cacheConfig, $database, $redis);

        $storage = Storage::create(StorageConfig::load());
        $ldap = Ldap::create(LdapConfig::load());

        $http = Utility::get()->http();
        $search = Search::create(SearchConfig::load(), $http);

        $authConfig = AuthConfig::load();
        $keycloak = $authConfig->enabled
            ? Keycloak::create(KeycloakConfig::load(), $http)
            : null;

        $throttle = RateLimitConfig::load();
        $limiter = new RateLimiter($throttle->requests, (float) $throttle->windowSeconds, $throttle->trustedHops);

        $pagePath = dirname(__DIR__) . '/templates/index.html';
        $page = @file_get_contents($pagePath);
        if ($page === false) {
            throw new \RuntimeException('cannot read page template: ' . $pagePath);
        }

        return new self(
            app: $app,
            database: $database,
            cache: $cache,
            redis: $redis,
            storage: $storage,
            ldap: $ldap,
            search: $search,
            keycloak: $keycloak,
            limiter: $limiter,
            hostname: $app->hostname,
            page: $page,
        );
    }

    /**
     * Handle one request through metrics, rate limit and the route table.
     *
     * @return array{0: int, 1: array<string, mixed>, 2: string}
     */
    public function handle(Request $request): array
    {
        MetricsMiddleware::begin();
        $response = Response::text(500, 'internal server error');
        try {
            $throttled = RateLimitMiddleware::check($request, $this->limiter);
            if ($throttled !== null) {
                $response = $throttled;
            } else {
                $response = Routes::dispatch($this, $request, $this->page);
            }
        } catch (\Throwable $error) {
            Utility::get()->log()->error('unhandled error: ' . $error->getMessage());
            $response = Response::text(500, 'internal server error');
        } finally {
            $status = (int) ($response[0] ?? 500);
            MetricsMiddleware::finish($request->method, $status);
        }
        return $response;
    }
}
