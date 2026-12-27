<?php

declare(strict_types=1);

namespace App\Config;

/** AUTH_*: choose the optional authentication driver. */
final class Auth
{
    public function __construct(
        public readonly bool $enabled = false,
        public readonly string $driver = '',
    ) {
    }

    /** Read AUTH_ENABLED and AUTH_DRIVER. Authentication is off by default. */
    public static function load(): self
    {
        if (!Env::boolean(Env::setting('AUTH_ENABLED'), 'AUTH_ENABLED', false)) {
            return new self();
        }
        $driver = strtolower(Env::setting('AUTH_DRIVER') ?? 'keycloak');
        if ($driver !== 'keycloak') {
            throw new ConfigException('AUTH_DRIVER must be keycloak, got "' . $driver . '"');
        }
        return new self(enabled: true, driver: 'keycloak');
    }
}
