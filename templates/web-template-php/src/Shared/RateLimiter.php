<?php

declare(strict_types=1);

namespace App\Shared;

/**
 * File-backed fixed-window limiter for write requests.
 *
 * POST, PUT, PATCH and DELETE are counted per client IP in a fixed window;
 * other methods pass through. Behind a reverse proxy the client IP comes from
 * X-Forwarded-For; only trusted_hops proxies on the right of that chain are
 * trusted. State lives in data/ratelimit so PHP-FPM workers share it.
 */
final class RateLimiter
{
    private const WRITE_METHODS = ['POST', 'PUT', 'PATCH', 'DELETE'];

    public function __construct(
        private readonly int $limit,
        private readonly float $windowSeconds,
        private readonly int $trustedHops,
    ) {
    }

    /** True for methods the limiter counts. */
    public static function isWriteMethod(string $method): bool
    {
        return in_array(strtoupper($method), self::WRITE_METHODS, true);
    }

    private static function parseIp(?string $value): ?string
    {
        if ($value === null) {
            return null;
        }
        $trimmed = trim($value);
        if (filter_var($trimmed, FILTER_VALIDATE_IP) === false) {
            return null;
        }
        $packed = @inet_pton($trimmed);
        return $packed === false ? null : (string) inet_ntop($packed);
    }

    /** Client IP used as the limiter key. */
    public function clientIp(?string $forwardedFor, ?string $peer): string
    {
        $peerIp = $peer !== null ? self::parseIp($peer) : null;
        $fallback = $peerIp ?? 'unknown';
        if ($this->trustedHops === 0) {
            return $fallback;
        }
        $chain = [];
        foreach (explode(',', $forwardedFor ?? '') as $part) {
            $part = trim($part);
            if ($part !== '') {
                $chain[] = $part;
            }
        }
        if ($peer !== null) {
            $chain[] = $peer;
        }
        $index = count($chain) - 1 - $this->trustedHops;
        if ($index < 0) {
            return $fallback;
        }
        return self::parseIp($chain[$index]) ?? $fallback;
    }

    /** Key for an incoming request. */
    public function keyFor(Request $request): string
    {
        return $this->clientIp($request->header('X-Forwarded-For'), $request->remoteAddr);
    }

    /** Count one request for key; false when the window is exhausted. */
    public function check(string $key, ?float $now = null): bool
    {
        $now ??= microtime(true);
        $dir = Paths::resolve('data/ratelimit');
        if (!is_dir($dir) && !@mkdir($dir, 0775, true) && !is_dir($dir)) {
            throw new \RuntimeException('cannot create rate limit directory: ' . $dir);
        }
        $path = $dir . '/' . sha1($key) . '.json';
        $handle = @fopen($path, 'c+');
        if ($handle === false) {
            throw new \RuntimeException('cannot open rate limit file: ' . $path);
        }
        try {
            if (!flock($handle, LOCK_EX)) {
                throw new \RuntimeException('cannot lock rate limit file: ' . $path);
            }
            $raw = stream_get_contents($handle);
            $state = is_string($raw) && $raw !== '' ? json_decode($raw, true) : null;
            if (!is_array($state) || !isset($state['started'], $state['count'])) {
                $state = ['started' => $now, 'count' => 0];
            }
            $started = (float) $state['started'];
            $count = (int) $state['count'];
            if ($now - $started >= $this->windowSeconds) {
                $started = $now;
                $count = 0;
            }
            $allowed = $count < $this->limit;
            if ($allowed) {
                $count++;
            }
            rewind($handle);
            ftruncate($handle, 0);
            fwrite($handle, (string) json_encode(['started' => $started, 'count' => $count]));
            fflush($handle);
            flock($handle, LOCK_UN);
            return $allowed;
        } finally {
            fclose($handle);
        }
    }

    /** True when the request may proceed. */
    public function allow(Request $request, ?float $now = null): bool
    {
        return $this->check($this->keyFor($request), $now);
    }
}
