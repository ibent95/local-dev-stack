<?php

declare(strict_types=1);

namespace App\Shared;

/**
 * Project-root path helpers. PHP-FPM may run with the working directory set
 * to the document root (public/), so relative runtime paths are resolved
 * against the project root instead of getcwd().
 */
final class Paths
{
    private function __construct()
    {
    }

    /** Absolute path to the project root (the folder holding cli.php). */
    public static function root(): string
    {
        return dirname(__DIR__, 2);
    }

    /** Resolve a relative path against the project root; absolute paths pass through. */
    public static function resolve(string $path): string
    {
        if (str_starts_with($path, '/') || preg_match('/^[A-Za-z]:[\\\\\\/]/', $path) === 1) {
            return $path;
        }
        return self::root() . '/' . ltrim($path, '/');
    }
}
