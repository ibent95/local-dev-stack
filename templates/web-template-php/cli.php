<?php

declare(strict_types=1);

/*
 * Command line entry point:
 *   php cli.php [serve|migrate|make <kind> <name>]
 */
require __DIR__ . '/bootstrap/autoload.php';

use App\Commands\Make;
use App\Commands\Migrate;
use App\Commands\Serve;

$args = array_slice($argv, 1);
$command = strtolower($args[0] ?? 'serve');

try {
    switch ($command) {
        case 'serve':
            Serve::run();
            break;
        case 'migrate':
            Migrate::run();
            break;
        case 'make':
            Make::run(array_slice($args, 1));
            break;
        default:
            fwrite(STDERR, "usage: php cli.php [serve|migrate|make <kind> <name>]\n");
            exit(1);
    }
} catch (Throwable $error) {
    fwrite(STDERR, $error->getMessage() . "\n");
    exit(1);
}
