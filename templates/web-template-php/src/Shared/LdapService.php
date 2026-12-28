<?php

declare(strict_types=1);

namespace App\Shared;

use App\Config\Ldap as LdapConfig;

/** LDAP connection and bind helper over the ldap extension. */
final class LdapService
{
    public function __construct(private readonly LdapConfig $config)
    {
    }

    /**
     * Connect, optionally upgrade to StartTLS and bind.
     * Bind errors never include the configured password.
     */
    public function connect(): \LDAP\Connection
    {
        if (!function_exists('ldap_connect')) {
            throw new LdapError('LDAP support requires the ldap extension');
        }
        $connection = @ldap_connect($this->config->url);
        if ($connection === false) {
            throw new LdapError('LDAP connection failed: invalid LDAP_URL');
        }
        ldap_set_option($connection, LDAP_OPT_PROTOCOL_VERSION, 3);
        @ldap_set_option($connection, LDAP_OPT_NETWORK_TIMEOUT, $this->config->timeout);
        @ldap_set_option($connection, LDAP_OPT_TIMELIMIT, $this->config->timeout);
        if ($this->config->insecure && defined('LDAP_OPT_X_TLS_REQUIRE_CERT')) {
            @ldap_set_option($connection, LDAP_OPT_X_TLS_REQUIRE_CERT, LDAP_OPT_X_TLS_NEVER);
        }
        if ($this->config->starttls) {
            if (!@ldap_start_tls($connection)) {
                throw new LdapError('LDAP StartTLS failed: ' . ldap_error($connection));
            }
        }
        if ($this->config->bindDn !== null) {
            $bound = @ldap_bind($connection, $this->config->bindDn, (string) $this->config->bindPassword);
        } else {
            $bound = @ldap_bind($connection);
        }
        if (!$bound) {
            throw new LdapError('LDAP bind failed: ' . ldap_error($connection));
        }
        return $connection;
    }

    /** Connect, bind and release the connection. */
    public function probe(): void
    {
        $connection = $this->connect();
        @ldap_unbind($connection);
    }
}
