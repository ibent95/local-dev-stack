<?php

declare(strict_types=1);

namespace App\Config;

/** DB_* settings: choose the SQL driver and connection fields. */
final class Database
{
    private const DRIVERS = ['sqlite', 'postgres', 'postgresql', 'mysql', 'mariadb'];

    public function __construct(
        public readonly string $driver,
        public readonly string $database,
        public readonly ?string $host = null,
        public readonly ?int $port = null,
        public readonly ?string $username = null,
        public readonly ?string $password = null,
    ) {
    }

    private static function normalize(string $value): string
    {
        $lowered = strtolower(trim($value));
        return $lowered === 'postgresql' ? 'postgres' : $lowered;
    }

    /** Read DB_DRIVER and the DB_* fields. SQLite at data/app.db is the default. */
    public static function load(): self
    {
        $driver = Env::setting('DB_DRIVER');
        $legacy = Env::setting('DB_CONNECTION');
        $legacyUrl = Env::setting('DATABASE_URL');
        if ($driver === null) {
            if ($legacy !== null) {
                throw new ConfigException('DB_CONNECTION was renamed; set DB_DRIVER to its previous value');
            }
            if ($legacyUrl !== null) {
                throw new ConfigException('DATABASE_URL is no longer supported; configure DB_DRIVER and DB_* instead');
            }
            $driver = 'sqlite';
        } elseif ($legacy !== null && self::normalize($driver) !== self::normalize($legacy)) {
            throw new ConfigException('DB_DRIVER and legacy DB_CONNECTION disagree; remove DB_CONNECTION');
        }

        $driver = strtolower(trim($driver));
        if (!in_array($driver, self::DRIVERS, true)) {
            throw new ConfigException('DB_DRIVER must be sqlite, postgres, postgresql, mysql, or mariadb');
        }
        if ($driver === 'sqlite') {
            return new self(
                driver: 'sqlite',
                database: Env::setting('DB_DATABASE') ?? 'data/app.db',
            );
        }
        if (in_array($driver, ['postgres', 'postgresql'], true)) {
            $defaultHost = 'postgres';
            $defaultPort = 5432;
        } elseif ($driver === 'mariadb') {
            $defaultHost = 'mariadb';
            $defaultPort = 3306;
        } else {
            $defaultHost = 'mysql';
            $defaultPort = 3306;
        }
        return new self(
            driver: self::normalize($driver),
            database: Env::setting('DB_DATABASE') ?? 'app',
            host: Env::setting('DB_HOST') ?? $defaultHost,
            port: Env::port('DB_PORT', $defaultPort),
            username: Env::setting('DB_USERNAME') ?? 'app',
            password: Env::setting('DB_PASSWORD'),
        );
    }
}
