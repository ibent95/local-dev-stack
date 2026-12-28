<?php

declare(strict_types=1);

namespace App\Config;

/** RATE_LIMIT_*: write-request throttling for the fixed-window limiter. */
final class RateLimit
{
    public function __construct(
        public readonly int $requests,
        public readonly int $windowSeconds,
        public readonly int $trustedHops,
    ) {
    }

    /** Read RATE_LIMIT_REQUESTS, RATE_LIMIT_WINDOW_SECONDS and RATE_LIMIT_TRUSTED_HOPS. */
    public static function load(): self
    {
        return new self(
            requests: Env::wholeNumber('RATE_LIMIT_REQUESTS', 60, 1),
            windowSeconds: Env::wholeNumber('RATE_LIMIT_WINDOW_SECONDS', 60, 1),
            trustedHops: Env::wholeNumber('RATE_LIMIT_TRUSTED_HOPS', 0, 0),
        );
    }
}
