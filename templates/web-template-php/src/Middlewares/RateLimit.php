<?php

declare(strict_types=1);

namespace App\Middlewares;

use App\Shared\RateLimiter;
use App\Shared\Request;
use App\Shared\Response;

/** Throttles write requests with the configured fixed-window limiter. */
final class RateLimit
{
    private function __construct()
    {
    }

    /**
     * Return a 429 response tuple when the write request is over the limit,
     * or null when it may proceed.
     *
     * @return array{0: int, 1: array<string, mixed>, 2: string}|null
     */
    public static function check(Request $request, RateLimiter $limiter): ?array
    {
        if (!RateLimiter::isWriteMethod($request->method)) {
            return null;
        }
        if ($limiter->allow($request)) {
            return null;
        }
        return Response::text(429, 'too many requests');
    }
}
