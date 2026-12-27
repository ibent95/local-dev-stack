<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Config\Database as DatabaseConfig;
use App\Shared\Database as SqlDatabase;

/** Build the SQL database service and verify it answers at startup. */
final class Database
{
    private function __construct()
    {
    }

    public static function create(DatabaseConfig $config): SqlDatabase
    {
        $database = new SqlDatabase($config);
        $database->ping();
        return $database;
    }
}
