<?php

declare(strict_types=1);

namespace App\Shared;

/**
 * Authentication helpers for handlers and page chrome.
 *
 * Handlers use these helpers instead of reading the session cookie themselves.
 * Existing page and health routes stay public: protect application routes
 * explicitly with requireSession or requireRole.
 */
final class AuthSession
{
    private function __construct()
    {
    }

    /**
     * Return the signed-in session, or null when anonymous or auth is disabled.
     *
     * @return array<string, mixed>|null
     */
    public static function optional(?string $cookieValue, ?KeycloakService $keycloak, CacheBackend $cache): ?array
    {
        if ($keycloak === null) {
            return null;
        }
        return $keycloak->session($cache, $cookieValue);
    }

    /**
     * Return the session or throw KeycloakError (404 disabled, 401 anonymous).
     *
     * @return array<string, mixed>
     */
    public static function requireSession(?string $cookieValue, ?KeycloakService $keycloak, CacheBackend $cache): array
    {
        if ($keycloak === null) {
            throw new KeycloakError('not_found', 'auth is disabled');
        }
        $session = $keycloak->session($cache, $cookieValue);
        if ($session === null) {
            throw new KeycloakError('rejected', 'login required');
        }
        return $session;
    }

    /**
     * Return the session when it holds role or throw KeycloakError (403).
     *
     * @return array<string, mixed>
     */
    public static function requireRole(
        ?string $cookieValue,
        ?KeycloakService $keycloak,
        CacheBackend $cache,
        string $role,
    ): array {
        $session = self::requireSession($cookieValue, $keycloak, $cache);
        $roles = $session['roles'] ?? [];
        if (!is_array($roles) || !in_array($role, $roles, true)) {
            throw new KeycloakError('forbidden', 'role required');
        }
        return $session;
    }

    /**
     * Page chrome values: auth enabled, signed-in name and logout CSRF token.
     *
     * @return array{auth_enabled: bool, signed_in: bool, user_name: string, logout_token: string}
     */
    public static function context(?string $cookieValue, ?KeycloakService $keycloak, CacheBackend $cache): array
    {
        if ($keycloak === null) {
            return ['auth_enabled' => false, 'signed_in' => false, 'user_name' => '', 'logout_token' => ''];
        }
        $session = $keycloak->session($cache, $cookieValue);
        if ($session === null) {
            return ['auth_enabled' => true, 'signed_in' => false, 'user_name' => '', 'logout_token' => ''];
        }
        return [
            'auth_enabled' => true,
            'signed_in' => true,
            'user_name' => (string) ($session['name'] ?? ''),
            'logout_token' => (string) ($session['logout_token'] ?? ''),
        ];
    }
}
