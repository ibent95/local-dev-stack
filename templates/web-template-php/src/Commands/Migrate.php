<?php

declare(strict_types=1);

namespace App\Commands;

use App\Bootstrap\Database as DatabaseBootstrap;
use App\Config\Database as DatabaseConfig;
use App\Shared\Database;
use App\Shared\Paths;

/** Apply migrations/*.sql once each through the configured SQL driver. */
final class Migrate
{
    private function __construct()
    {
    }

    public static function run(): void
    {
        $database = DatabaseBootstrap::create(DatabaseConfig::load());
        $database->execute(
            'CREATE TABLE IF NOT EXISTS schema_migrations ('
            . 'version VARCHAR(255) PRIMARY KEY, '
            . 'applied_at VARCHAR(64) NOT NULL)'
        );
        $applied = [];
        foreach ($database->query('SELECT version FROM schema_migrations') as $row) {
            $applied[(string) $row['version']] = true;
        }
        $paths = glob(Paths::root() . '/migrations/*.sql') ?: [];
        sort($paths, SORT_STRING);
        $count = 0;
        foreach ($paths as $path) {
            $version = basename($path);
            if (isset($applied[$version])) {
                continue;
            }
            $script = @file_get_contents($path);
            if ($script === false) {
                throw new \RuntimeException('cannot read migration: ' . $path);
            }
            $database->transaction(static function (Database $db) use ($script, $version): void {
                $db->runScript($script);
                $db->execute(
                    'INSERT INTO schema_migrations (version, applied_at) VALUES (?, ?)',
                    [$version, gmdate('Y-m-d\TH:i:s\Z')]
                );
            });
            $count++;
        }
        echo 'migrations applied (' . $count . " new)\n";
    }
}
