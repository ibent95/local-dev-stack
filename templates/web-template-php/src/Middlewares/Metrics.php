<?php

declare(strict_types=1);

namespace App\Middlewares;

use App\Shared\Metrics as MetricsStore;

/** Counts every request around dispatch for GET /metrics. */
final class Metrics
{
    private function __construct()
    {
    }

    public static function begin(): void
    {
        MetricsStore::begin();
    }

    public static function finish(string $method, int $status): void
    {
        MetricsStore::finish($method, $status);
    }
}
