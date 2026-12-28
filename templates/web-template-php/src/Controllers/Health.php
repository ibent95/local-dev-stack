<?php

declare(strict_types=1);

namespace App\Controllers;

use App\Bootstrap\Kernel;
use App\Shared\Response;
use App\Shared\Utility;

/** Readiness probe: 200 only while the database answers. */
final class Health
{
    private function __construct()
    {
    }

    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function index(Kernel $services): array
    {
        try {
            $services->database->ping();
        } catch (\Throwable $error) {
            Utility::get()->log()->error('health check failed: ' . $error->getMessage());
            return Response::text(503, 'unavailable');
        }
        return Response::text(200, 'ok');
    }
}
