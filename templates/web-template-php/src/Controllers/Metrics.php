<?php

declare(strict_types=1);

namespace App\Controllers;

use App\Shared\Metrics as MetricsStore;

/** GET /metrics: process HTTP counters in Prometheus text format. */
final class Metrics
{
    private function __construct()
    {
    }

    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function index(): array
    {
        return [
            200,
            ['Content-Type' => 'text/plain; version=0.0.4; charset=utf-8'],
            MetricsStore::render(),
        ];
    }
}
