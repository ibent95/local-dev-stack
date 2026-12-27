<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Config\Keycloak as KeycloakConfig;
use App\Shared\Http;
use App\Shared\KeycloakService;

/** Build the optional Keycloak service (OIDC discovery runs in the constructor). */
final class Keycloak
{
    private function __construct()
    {
    }

    public static function create(?KeycloakConfig $config, Http $http): ?KeycloakService
    {
        if ($config === null) {
            return null;
        }
        return new KeycloakService($config, $http, (float) $config->timeout);
    }
}
