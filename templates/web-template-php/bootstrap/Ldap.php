<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Config\Ldap as LdapConfig;
use App\Shared\LdapService;

/** Build the optional LDAP service and probe connect + bind at startup. */
final class Ldap
{
    private function __construct()
    {
    }

    public static function create(?LdapConfig $config): ?LdapService
    {
        if ($config === null) {
            return null;
        }
        $ldap = new LdapService($config);
        $ldap->probe();
        return $ldap;
    }
}
