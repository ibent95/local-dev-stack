<?php

declare(strict_types=1);

namespace App\Shared;

use App\Config\Database as DatabaseConfig;
use PDO;
use PDOException;

/** PDO connection wrapper for SQLite, PostgreSQL and MySQL/MariaDB. */
final class Database
{
    private ?PDO $connection = null;

    public function __construct(private readonly DatabaseConfig $config)
    {
    }

    public function driver(): string
    {
        return $this->config->driver;
    }

    private function connect(): PDO
    {
        if ($this->connection !== null) {
            return $this->connection;
        }
        $config = $this->config;
        $options = [
            PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
            PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
        ];
        try {
            if ($config->driver === 'sqlite') {
                $path = $config->database;
                if ($path !== ':memory:') {
                    $path = Paths::resolve($path);
                    $parent = dirname($path);
                    if (!is_dir($parent) && !@mkdir($parent, 0775, true) && !is_dir($parent)) {
                        throw new DatabaseError('cannot create SQLite directory: ' . $parent);
                    }
                }
                $options[PDO::ATTR_TIMEOUT] = 10;
                $pdo = new PDO('sqlite:' . $path, null, null, $options);
                $pdo->exec('PRAGMA busy_timeout = 10000');
            } elseif ($config->driver === 'postgres') {
                $options[PDO::ATTR_EMULATE_PREPARES] = false;
                $dsn = sprintf(
                    'pgsql:host=%s;port=%d;dbname=%s',
                    $config->host ?? 'postgres',
                    $config->port ?? 5432,
                    $config->database
                );
                $pdo = new PDO($dsn, $config->username ?? 'app', $config->password ?? '', $options);
            } else {
                $options[PDO::ATTR_EMULATE_PREPARES] = false;
                $options[PDO::ATTR_TIMEOUT] = 10;
                $dsn = sprintf(
                    'mysql:host=%s;port=%d;dbname=%s;charset=utf8mb4',
                    $config->host ?? 'mysql',
                    $config->port ?? 3306,
                    $config->database
                );
                $pdo = new PDO($dsn, $config->username ?? 'app', $config->password ?? '', $options);
            }
        } catch (PDOException $error) {
            throw new DatabaseError('database connection failed: ' . $error->getMessage());
        }
        $this->connection = $pdo;
        return $pdo;
    }

    /** Raise DatabaseError when the database does not answer. */
    public function ping(): void
    {
        try {
            $this->connect()->query('SELECT 1')->fetch();
        } catch (DatabaseError $error) {
            throw $error;
        } catch (\Throwable $error) {
            throw new DatabaseError('database connection failed: ' . $error->getMessage());
        }
    }

    /** Run a statement and return the affected row count. */
    public function execute(string $sql, array $params = []): int
    {
        try {
            $statement = $this->connect()->prepare($sql);
            $statement->execute(array_values($params));
            return $statement->rowCount();
        } catch (PDOException $error) {
            throw new DatabaseError('database statement failed: ' . $error->getMessage());
        }
    }

    /**
     * Run a SELECT and return rows keyed by column name.
     *
     * @return array<int, array<string, mixed>>
     */
    public function query(string $sql, array $params = []): array
    {
        try {
            $statement = $this->connect()->prepare($sql);
            $statement->execute(array_values($params));
            return $statement->fetchAll();
        } catch (PDOException $error) {
            throw new DatabaseError('database query failed: ' . $error->getMessage());
        }
    }

    /** Run a SQL script that may contain several simple statements. */
    public function runScript(string $script): void
    {
        foreach (explode(';', $script) as $statement) {
            $cleaned = trim($statement);
            if ($cleaned !== '') {
                $this->execute($cleaned);
            }
        }
    }

    /** Run callback inside a transaction; rolls back and rethrows on failure. */
    public function transaction(callable $callback): mixed
    {
        $pdo = $this->connect();
        try {
            $pdo->beginTransaction();
            $result = $callback($this);
            $pdo->commit();
            return $result;
        } catch (\Throwable $error) {
            if ($pdo->inTransaction()) {
                $pdo->rollBack();
            }
            throw $error;
        }
    }
}
