<?php

declare(strict_types=1);

namespace App\Config;

/** KEYCLOAK_* settings: validate the OIDC client configuration. */
final class Keycloak
{
    public function __construct(
        public readonly string $issuer,
        public readonly string $internalIssuer,
        public readonly string $clientId,
        public readonly ?string $clientSecret,
        public readonly string $redirectUri,
        public readonly string $postLogoutRedirectUri,
        public readonly bool $allowInsecureHttp,
        public readonly int $sessionTtl,
        public readonly int $timeout,
    ) {
    }

    private static function required(?string $value, string $name): string
    {
        if ($value === null) {
            throw new ConfigException($name . ' is required for AUTH_DRIVER=keycloak');
        }
        return $value;
    }

    private static function endpoint(string $value, string $name, bool $allowHttp): string
    {
        $parsed = parse_url($value);
        if (
            $parsed === false ||
            !in_array($parsed['scheme'] ?? '', ['http', 'https'], true) ||
            empty($parsed['host']) ||
            isset($parsed['user']) ||
            isset($parsed['pass']) ||
            isset($parsed['query']) ||
            isset($parsed['fragment']) ||
            ($parsed['port'] ?? null) === 0
        ) {
            throw new ConfigException($name . ' must be a URL without credentials, query, or fragment');
        }
        if ($parsed['scheme'] === 'http' && !$allowHttp) {
            throw new ConfigException(
                'Keycloak HTTP requires KEYCLOAK_ALLOW_INSECURE_HTTP=true for development'
            );
        }
        return $value;
    }

    private static function seconds(string $name, int $fallback, int $minimum, int $maximum): int
    {
        $value = Env::setting($name);
        if ($value === null) {
            return $fallback;
        }
        if (!ctype_digit($value) || (int) $value < $minimum || (int) $value > $maximum) {
            throw new ConfigException($name . ' must be from ' . $minimum . ' to ' . $maximum);
        }
        return (int) $value;
    }

    private static function origin(string $value): string
    {
        $parsed = parse_url($value);
        return ($parsed['scheme'] ?? '') . '://' . ($parsed['host'] ?? '')
            . (isset($parsed['port']) ? ':' . $parsed['port'] : '');
    }

    /** Read and validate KEYCLOAK_* for AUTH_DRIVER=keycloak. */
    public static function load(): self
    {
        $allowHttp = Env::boolean(
            Env::setting('KEYCLOAK_ALLOW_INSECURE_HTTP'),
            'KEYCLOAK_ALLOW_INSECURE_HTTP',
            false
        );
        $issuer = self::endpoint(
            self::required(Env::setting('KEYCLOAK_ISSUER'), 'KEYCLOAK_ISSUER'),
            'KEYCLOAK_ISSUER',
            $allowHttp
        );
        $internalRaw = Env::setting('KEYCLOAK_INTERNAL_ISSUER');
        $internal = $internalRaw !== null
            ? self::endpoint($internalRaw, 'KEYCLOAK_INTERNAL_ISSUER', $allowHttp)
            : $issuer;
        foreach (['KEYCLOAK_ISSUER' => $issuer, 'KEYCLOAK_INTERNAL_ISSUER' => $internal] as $name => $value) {
            $path = parse_url($value, PHP_URL_PATH) ?? '';
            if ($path === '/' || str_ends_with($path, '/')) {
                throw new ConfigException($name . ' must be a realm issuer without a trailing slash');
            }
        }
        $clientId = self::required(Env::setting('KEYCLOAK_CLIENT_ID'), 'KEYCLOAK_CLIENT_ID');
        if (strlen($clientId) > 256) {
            throw new ConfigException('KEYCLOAK_CLIENT_ID must be nonempty and at most 256 bytes');
        }
        $clientSecret = Env::setting('KEYCLOAK_CLIENT_SECRET');
        if ($clientSecret !== null && trim($clientSecret) === '') {
            throw new ConfigException('KEYCLOAK_CLIENT_SECRET must not be blank');
        }
        $redirectUri = self::endpoint(
            self::required(Env::setting('KEYCLOAK_REDIRECT_URI'), 'KEYCLOAK_REDIRECT_URI'),
            'KEYCLOAK_REDIRECT_URI',
            $allowHttp
        );
        if (parse_url($redirectUri, PHP_URL_PATH) !== '/auth/callback') {
            throw new ConfigException('KEYCLOAK_REDIRECT_URI must end in /auth/callback');
        }
        $defaultLogout = self::origin($redirectUri) . '/';
        $logoutRaw = Env::setting('KEYCLOAK_POST_LOGOUT_REDIRECT_URI');
        $postLogout = $logoutRaw !== null
            ? self::endpoint($logoutRaw, 'KEYCLOAK_POST_LOGOUT_REDIRECT_URI', $allowHttp)
            : $defaultLogout;
        if (self::origin($postLogout) !== self::origin($redirectUri)) {
            throw new ConfigException(
                "KEYCLOAK_POST_LOGOUT_REDIRECT_URI must have the callback's origin"
            );
        }
        return new self(
            issuer: $issuer,
            internalIssuer: $internal,
            clientId: $clientId,
            clientSecret: $clientSecret,
            redirectUri: $redirectUri,
            postLogoutRedirectUri: $postLogout,
            allowInsecureHttp: $allowHttp,
            sessionTtl: self::seconds('KEYCLOAK_SESSION_TTL_SECONDS', 3600, 60, 86400),
            timeout: self::seconds('KEYCLOAK_TIMEOUT_SECONDS', 10, 1, 60),
        );
    }
}
