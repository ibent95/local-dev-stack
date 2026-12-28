<?php

declare(strict_types=1);

namespace App\Config;

/**
 * Shared environment readers and validators.
 *
 * Every method throws ConfigException with the variable name, so a bad value
 * stops the request / command with a useful message. Values come from the
 * process environment first and the project's .env file second.
 */
final class Env
{
    /** @var array<string, string>|null */
    private static ?array $dotenv = null;

    private function __construct()
    {
    }

    private static function loadDotenv(): void
    {
        if (self::$dotenv !== null) {
            return;
        }
        self::$dotenv = [];
        $path = dirname(__DIR__) . DIRECTORY_SEPARATOR . '.env';
        if (!is_file($path)) {
            return;
        }
        foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
            $line = trim($line);
            if ($line === '' || str_starts_with($line, '#') || !str_contains($line, '=')) {
                continue;
            }
            [$key, $value] = explode('=', $line, 2);
            $key = trim($key);
            $value = trim($value);
            if (strlen($value) >= 2 && (
                ($value[0] === '"' && str_ends_with($value, '"')) ||
                ($value[0] === "'" && str_ends_with($value, "'"))
            )) {
                $value = substr($value, 1, -1);
            }
            if ($key !== '') {
                self::$dotenv[$key] = $value;
            }
        }
    }

    /** Return the trimmed value of name, or null when unset or empty. */
    public static function setting(string $name): ?string
    {
        $value = getenv($name);
        if ($value === false) {
            $value = $_ENV[$name] ?? $_SERVER[$name] ?? null;
        }
        if ($value === null) {
            self::loadDotenv();
            $value = self::$dotenv[$name] ?? null;
        }
        if ($value === null) {
            return null;
        }
        $value = trim((string) $value);
        return $value === '' ? null : $value;
    }

    /** Read a true/false (or 1/0) value, falling back when unset. */
    public static function boolean(?string $value, string $name, bool $fallback = false): bool
    {
        if ($value === null) {
            return $fallback;
        }
        $lowered = strtolower(trim($value));
        if ($lowered === 'true' || $lowered === '1') {
            return true;
        }
        if ($lowered === 'false' || $lowered === '0') {
            return false;
        }
        throw new ConfigException($name . ' must be true or false');
    }

    /** Read name as a TCP port. */
    public static function port(string $name, int $fallback): int
    {
        $value = self::setting($name);
        if ($value === null) {
            return $fallback;
        }
        if (!ctype_digit($value) || (int) $value < 1 || (int) $value > 65535) {
            throw new ConfigException(
                $name . ' must be a port from 1 to 65535, got "' . $value . '"'
            );
        }
        return (int) $value;
    }

    /** Read name as an IPv4/IPv6 address. */
    public static function ipAddress(string $name, string $fallback): string
    {
        $value = self::setting($name);
        if ($value === null) {
            return $fallback;
        }
        if (filter_var($value, FILTER_VALIDATE_IP) === false) {
            throw new ConfigException(
                $name . ' must be a valid IP address, got "' . $value . '"'
            );
        }
        return $value;
    }

    /** Read name as a URL with one of schemes; null when unset. */
    public static function url(string $name, array $schemes): ?string
    {
        $value = self::setting($name);
        if ($value === null) {
            return null;
        }
        $parsed = parse_url($value);
        if ($parsed === false || empty($parsed['scheme']) || empty($parsed['host'])) {
            throw new ConfigException($name . ' is not a valid URL');
        }
        if (!in_array($parsed['scheme'], $schemes, true)) {
            throw new ConfigException(
                $name . ' must use one of: ' . implode(', ', $schemes)
            );
        }
        return $value;
    }

    /** Read name as a whole number of at least minimum. */
    public static function wholeNumber(string $name, int $fallback, int $minimum): int
    {
        $value = self::setting($name);
        if ($value === null) {
            return $fallback;
        }
        if (!ctype_digit($value) || (int) $value < $minimum) {
            if ($minimum > 0) {
                throw new ConfigException(
                    $name . ' must be a whole number of at least ' . $minimum
                );
            }
            throw new ConfigException($name . ' must be a non-negative whole number');
        }
        return (int) $value;
    }
}
