<?php

declare(strict_types=1);

/*
 * Composer-free PSR-4 autoloader:
 *   App\Config\*    -> config/
 *   App\Bootstrap\* -> bootstrap/
 *   App\*           -> src/
 */
spl_autoload_register(static function (string $class): void {
    $root = dirname(__DIR__);
    $map = [
        'App\\Config\\' => $root . '/config/',
        'App\\Bootstrap\\' => $root . '/bootstrap/',
        'App\\' => $root . '/src/',
    ];
    foreach ($map as $prefix => $directory) {
        if (!str_starts_with($class, $prefix)) {
            continue;
        }
        $relative = substr($class, strlen($prefix));
        $path = $directory . str_replace('\\', '/', $relative) . '.php';
        if (is_file($path)) {
            require $path;
        }
        return;
    }
});
