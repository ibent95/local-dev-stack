<?php

declare(strict_types=1);

namespace App\Shared;

/**
 * Process-wide HTTP counters shared across PHP-FPM workers through a locked
 * JSON file under data/metrics. Rendered as Prometheus text on /metrics.
 */
final class Metrics
{
    private function __construct()
    {
    }

    private static function file(): string
    {
        $dir = Paths::resolve('data/metrics');
        if (!is_dir($dir) && !@mkdir($dir, 0775, true) && !is_dir($dir)) {
            throw new \RuntimeException('cannot create metrics directory: ' . $dir);
        }
        return $dir . '/state.json';
    }

    /**
     * Update the shared state under an exclusive lock.
     *
     * @param callable(array<string, mixed>&): void $update
     */
    private static function withState(callable $update): void
    {
        $path = self::file();
        $handle = @fopen($path, 'c+');
        if ($handle === false) {
            throw new \RuntimeException('cannot open metrics file: ' . $path);
        }
        try {
            if (!flock($handle, LOCK_EX)) {
                throw new \RuntimeException('cannot lock metrics file: ' . $path);
            }
            $raw = stream_get_contents($handle);
            $state = is_string($raw) && $raw !== '' ? json_decode($raw, true) : null;
            if (!is_array($state)) {
                $state = ['in_flight' => 0, 'requests' => []];
            }
            $state += ['in_flight' => 0, 'requests' => []];
            if (!is_array($state['requests'])) {
                $state['requests'] = [];
            }
            $update($state);
            rewind($handle);
            ftruncate($handle, 0);
            fwrite($handle, (string) json_encode($state, JSON_UNESCAPED_SLASHES));
            fflush($handle);
            flock($handle, LOCK_UN);
        } finally {
            fclose($handle);
        }
    }

    /** Count a request as currently being handled. */
    public static function begin(): void
    {
        self::withState(static function (array &$state): void {
            $state['in_flight'] = (int) $state['in_flight'] + 1;
        });
    }

    /** Record a finished request by method and HTTP status. */
    public static function finish(string $method, int $status): void
    {
        self::withState(static function (array &$state) use ($method, $status): void {
            $state['in_flight'] = max(0, (int) $state['in_flight'] - 1);
            $key = strtoupper($method) . '|' . $status;
            $state['requests'][$key] = (int) ($state['requests'][$key] ?? 0) + 1;
        });
    }

    /** Prometheus text exposition of the current counters. */
    public static function render(): string
    {
        $state = ['in_flight' => 0, 'requests' => []];
        $path = self::file();
        if (is_file($path)) {
            $handle = @fopen($path, 'r');
            if ($handle !== false) {
                try {
                    if (flock($handle, LOCK_SH)) {
                        $raw = stream_get_contents($handle);
                        $decoded = is_string($raw) && $raw !== '' ? json_decode($raw, true) : null;
                        if (is_array($decoded)) {
                            $state['in_flight'] = (int) ($decoded['in_flight'] ?? 0);
                            $state['requests'] = is_array($decoded['requests'] ?? null) ? $decoded['requests'] : [];
                        }
                        flock($handle, LOCK_UN);
                    }
                } finally {
                    fclose($handle);
                }
            }
        }
        $requests = $state['requests'];
        ksort($requests);
        $lines = [
            '# HELP app_http_in_flight HTTP requests currently being handled.',
            '# TYPE app_http_in_flight gauge',
            'app_http_in_flight ' . $state['in_flight'],
            '# HELP app_http_requests_total HTTP requests handled.',
            '# TYPE app_http_requests_total counter',
        ];
        foreach ($requests as $key => $count) {
            $parts = explode('|', (string) $key, 2);
            if (count($parts) !== 2) {
                continue;
            }
            [$method, $status] = $parts;
            $lines[] = sprintf(
                'app_http_requests_total{method="%s",status="%s"} %d',
                addcslashes($method, "\"\\\n"),
                addcslashes($status, "\"\\\n"),
                (int) $count
            );
        }
        return implode("\n", $lines) . "\n";
    }
}
