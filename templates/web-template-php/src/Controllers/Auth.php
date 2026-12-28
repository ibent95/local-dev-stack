<?php

declare(strict_types=1);

namespace App\Controllers;

use App\Bootstrap\Kernel;
use App\Shared\AuthSession;
use App\Shared\KeycloakError;
use App\Shared\KeycloakService;
use App\Shared\Request;
use App\Shared\Response;
use App\Shared\Utility;

/** Keycloak login, callback, identity and logout handlers. */
final class Auth
{
    private const MESSAGES = [
        400 => 'invalid or expired login',
        401 => 'authentication failed',
        403 => 'forbidden',
        404 => 'auth is disabled',
        503 => 'authentication provider unavailable',
    ];

    private function __construct()
    {
    }

    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function errorResponse(KeycloakError $error): array
    {
        $status = $error->status();
        if ($status >= 500) {
            Utility::get()->log()->error('auth error: ' . $error->getMessage());
        }
        $headers = ['Cache-Control' => 'no-store'];
        if ($status === 401) {
            $headers['Referrer-Policy'] = 'no-referrer';
        }
        return Response::text($status, self::MESSAGES[$status] ?? 'internal server error', $headers);
    }

    /** Return the first scalar query value as a string. */
    private static function first(array $query, string $key): string
    {
        $value = $query[$key] ?? '';
        if (is_array($value)) {
            $value = reset($value);
        }
        return is_scalar($value) ? (string) $value : '';
    }

    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function login(Kernel $services, Request $request): array
    {
        /** @var KeycloakService $keycloak */
        $keycloak = $services->keycloak;
        [$url, $cookie] = $keycloak->begin($services->cache);
        return Response::empty(302, [
            'Location' => $url,
            'Cache-Control' => 'no-store',
            'Referrer-Policy' => 'no-referrer',
            'Set-Cookie' => $cookie,
        ]);
    }

    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function callback(Kernel $services, Request $request): array
    {
        /** @var KeycloakService $keycloak */
        $keycloak = $services->keycloak;
        $query = $request->query;
        $authHeaders = ['Cache-Control' => 'no-store', 'Referrer-Policy' => 'no-referrer'];
        if (self::first($query, 'error') !== '') {
            return Response::text(401, self::MESSAGES[401], $authHeaders);
        }
        $issuer = self::first($query, 'iss');
        if ($issuer !== '' && !$keycloak->matchesIssuer($issuer)) {
            return Response::text(400, self::MESSAGES[400], $authHeaders);
        }
        $cookie = $keycloak->complete(
            $services->cache,
            $request->cookie(KeycloakService::FLOW_COOKIE),
            self::first($query, 'state'),
            self::first($query, 'code'),
            $request->cookie(KeycloakService::SESSION_COOKIE)
        );
        $authHeaders['Location'] = '/';
        $authHeaders['Set-Cookie'] = [$cookie, $keycloak->clearFlowCookie()];
        return Response::empty(303, $authHeaders);
    }

    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function me(Kernel $services, Request $request): array
    {
        /** @var KeycloakService $keycloak */
        $keycloak = $services->keycloak;
        $session = AuthSession::optional(
            $request->cookie(KeycloakService::SESSION_COOKIE),
            $keycloak,
            $services->cache
        );
        $headers = ['Cache-Control' => 'no-store'];
        if ($session === null) {
            return Response::empty(401, $headers);
        }
        $identity = [
            'subject' => (string) ($session['subject'] ?? ''),
            'name' => (string) ($session['name'] ?? ''),
        ];
        $roles = $session['roles'] ?? [];
        if (is_array($roles) && $roles !== []) {
            $identity['roles'] = $roles;
        }
        $headers['Content-Type'] = 'application/json; charset=utf-8';
        return [
            200,
            $headers,
            (string) json_encode($identity, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE),
        ];
    }

    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function logout(Kernel $services, Request $request): array
    {
        /** @var KeycloakService $keycloak */
        $keycloak = $services->keycloak;
        $headers = ['Cache-Control' => 'no-store', 'Referrer-Policy' => 'no-referrer'];
        $cookie = $request->cookie(KeycloakService::SESSION_COOKIE);
        if ($cookie === null || $cookie === '') {
            return Response::empty(401, $headers);
        }
        $url = $keycloak->logout($services->cache, $cookie, self::first($request->form(), 'token'));
        if ($url === null) {
            return Response::empty(403, $headers);
        }
        $headers['Location'] = $url;
        $headers['Set-Cookie'] = $keycloak->clearSessionCookie();
        return Response::empty(303, $headers);
    }
}
