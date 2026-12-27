<?php

declare(strict_types=1);

namespace App\Config;

/** LDAP_* settings: validate the optional directory parameters. */
final class Ldap
{
    public function __construct(
        public readonly string $url,
        public readonly bool $starttls,
        public readonly int $timeout,
        public readonly ?string $bindDn,
        public readonly ?string $bindPassword,
        public readonly bool $insecure,
    ) {
    }

    /** Read LDAP_*; null when LDAP_ENABLED is false. */
    public static function load(): ?self
    {
        if (!Env::boolean(Env::setting('LDAP_ENABLED'), 'LDAP_ENABLED', false)) {
            return null;
        }
        $rawUrl = Env::setting('LDAP_URL');
        if ($rawUrl === null) {
            throw new ConfigException('LDAP_URL is required when LDAP_ENABLED is true');
        }
        $parsed = parse_url($rawUrl);
        if (
            $parsed === false ||
            !in_array($parsed['scheme'] ?? '', ['ldap', 'ldaps'], true) ||
            empty($parsed['host']) ||
            isset($parsed['user']) ||
            isset($parsed['pass']) ||
            !in_array($parsed['path'] ?? '', ['', '/'], true) ||
            isset($parsed['query']) ||
            isset($parsed['fragment']) ||
            ($parsed['port'] ?? null) === 0
        ) {
            throw new ConfigException(
                'LDAP_URL must contain only an LDAP(S) host and optional nonzero port, without credentials'
            );
        }
        $starttls = Env::boolean(Env::setting('LDAP_STARTTLS'), 'LDAP_STARTTLS', false);
        $allowInsecure = Env::boolean(Env::setting('LDAP_ALLOW_INSECURE'), 'LDAP_ALLOW_INSECURE', false);
        if ($parsed['scheme'] === 'ldaps' && $starttls) {
            throw new ConfigException('LDAP_STARTTLS requires an ldap:// URL, not ldaps://');
        }
        if ($parsed['scheme'] === 'ldap' && !$starttls && !$allowInsecure) {
            throw new ConfigException(
                'LDAP requires ldaps:// or LDAP_STARTTLS=true; set LDAP_ALLOW_INSECURE=true only for development'
            );
        }
        $dn = Env::setting('LDAP_BIND_DN');
        $password = Env::setting('LDAP_BIND_PASSWORD');
        if (($dn === null) !== ($password === null)) {
            throw new ConfigException('LDAP_BIND_DN and LDAP_BIND_PASSWORD must both be set or both be empty');
        }
        $timeout = Env::setting('LDAP_TIMEOUT_SECONDS') ?? '10';
        if (!ctype_digit($timeout) || (int) $timeout < 1 || (int) $timeout > 3600) {
            throw new ConfigException('LDAP_TIMEOUT_SECONDS must be from 1 to 3600');
        }
        return new self(
            url: $rawUrl,
            starttls: $starttls,
            timeout: (int) $timeout,
            bindDn: $dn,
            bindPassword: $password,
            insecure: $parsed['scheme'] === 'ldap' && !$starttls,
        );
    }
}
