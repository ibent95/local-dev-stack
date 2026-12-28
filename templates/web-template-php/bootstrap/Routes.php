<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Controllers\Auth as AuthController;
use App\Controllers\Health;
use App\Controllers\Home;
use App\Controllers\Metrics;
use App\Requests\RequestError;
use App\Shared\KeycloakError;
use App\Shared\RateLimiter;
use App\Shared\Request;
use App\Shared\Response;
use App\Shared\Utility;

/** Route table: static files, /health, /metrics, optional auth and the page. */
final class Routes
{
    private const MIME_TYPES = [
        'css' => 'text/css; charset=utf-8',
        'js' => 'text/javascript; charset=utf-8',
        'svg' => 'image/svg+xml',
        'png' => 'image/png',
        'jpg' => 'image/jpeg',
        'jpeg' => 'image/jpeg',
        'gif' => 'image/gif',
        'ico' => 'image/x-icon',
        'webp' => 'image/webp',
        'woff2' => 'font/woff2',
        'txt' => 'text/plain; charset=utf-8',
        'json' => 'application/json; charset=utf-8',
    ];

    private function __construct()
    {
    }

    /**
     * Dispatch one request to its controller.
     *
     * @return array{0: int, 1: array<string, mixed>, 2: string}
     */
    public static function dispatch(Kernel $services, Request $request, string $page): array
    {
        $method = strtoupper($request->method);
        $path = $request->path;

        if (str_starts_with($path, '/static/')) {
            return $method === 'GET' ? self::staticFile($path) : self::methodNotAllowed();
        }
        if ($path === '/health') {
            return $method === 'GET' ? Health::index($services) : self::methodNotAllowed();
        }
        if ($path === '/metrics') {
            return $method === 'GET' ? Metrics::index() : self::methodNotAllowed();
        }
        if (str_starts_with($path, '/auth/')) {
            $expected = $path === '/auth/logout' ? 'POST' : 'GET';
            if ($method !== $expected) {
                return self::methodNotAllowed();
            }
            if ($services->keycloak === null) {
                return Response::text(404, 'auth is disabled');
            }
            try {
                return match ($path) {
                    '/auth/login' => AuthController::login($services, $request),
                    '/auth/callback' => AuthController::callback($services, $request),
                    '/auth/me' => AuthController::me($services, $request),
                    '/auth/logout' => AuthController::logout($services, $request),
                    default => Response::text(404, 'not found'),
                };
            } catch (KeycloakError $error) {
                return AuthController::errorResponse($error);
            }
        }
        if ($path === '/') {
            if ($method !== 'GET') {
                return self::methodNotAllowed();
            }
            try {
                return Home::index($services, $page, $request);
            } catch (KeycloakError $error) {
                Utility::get()->log()->error('page auth error: ' . $error->getMessage());
                return AuthController::errorResponse($error);
            } catch (RequestError $error) {
                return Response::text($error->status, $error->getMessage());
            }
        }
        if ($path === '/greet') {
            if ($method !== 'POST') {
                return self::methodNotAllowed();
            }
            try {
                return Home::greet($request);
            } catch (RequestError $error) {
                return Response::text($error->status, $error->getMessage());
            }
        }
        return Response::text(404, 'not found');
    }

    private static function methodNotAllowed(): array
    {
        return Response::text(405, 'method not allowed');
    }

    /**
     * Serve one file from public/static, refusing paths outside it.
     *
     * @return array{0: int, 1: array<string, mixed>, 2: string}
     */
    private static function staticFile(string $path): array
    {
        $root = dirname(__DIR__) . '/public/static';
        $realRoot = realpath($root);
        if ($realRoot === false) {
            return Response::text(404, 'not found');
        }
        $relative = rawurldecode(substr($path, strlen('/static/')));
        if ($relative === '' || str_contains($relative, "\0")) {
            return Response::text(404, 'not found');
        }
        $target = realpath($root . '/' . $relative);
        if (
            $target === false ||
            !is_file($target) ||
            !str_starts_with($target, $realRoot . DIRECTORY_SEPARATOR)
        ) {
            return Response::text(404, 'not found');
        }
        $content = @file_get_contents($target);
        if ($content === false) {
            return Response::text(404, 'not found');
        }
        $extension = strtolower(pathinfo($target, PATHINFO_EXTENSION));
        $type = self::MIME_TYPES[$extension] ?? 'application/octet-stream';
        return [200, ['Content-Type' => $type], $content];
    }
}
