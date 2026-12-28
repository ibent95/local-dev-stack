<?php

declare(strict_types=1);

namespace App\Config;

/** Validated HTTP listener settings, APP_ENV and APP_DEBUG. */
final class App
{
    public function __construct(
        public readonly string $environment,
        public readonly bool $debug,
        public readonly string $bindAddr,
        public readonly int $port,
        public readonly string $logLevel,
        public readonly string $hostname,
    ) {
    }

    /** Parse APP_ENV; unset means production. */
    public static function parseEnvironment(?string $value): string
    {
        if ($value === null || trim($value) === '') {
            return 'production';
        }
        $lowered = strtolower(trim($value));
        if (in_array($lowered, ['develop', 'development', 'dev', 'local'], true)) {
            return 'develop';
        }
        if (in_array($lowered, ['staging', 'stage'], true)) {
            return 'staging';
        }
        if (in_array($lowered, ['production', 'prod'], true)) {
            return 'production';
        }
        throw new ConfigException(
            'APP_ENV must be develop, staging or production, got "' . $value . '"'
        );
    }

    /** Read BIND_ADDR, PORT, APP_ENV, APP_DEBUG, LOG_LEVEL and HOSTNAME. */
    public static function load(): self
    {
        $environment = self::parseEnvironment(Env::setting('APP_ENV'));
        $debug = Env::boolean(Env::setting('APP_DEBUG'), 'APP_DEBUG', $environment === 'develop');
        $logLevel = strtolower(Env::setting('LOG_LEVEL') ?? '');
        if ($logLevel === '') {
            $logLevel = $environment === 'develop' ? 'debug' : 'info';
        }
        $levels = ['error', 'warn', 'info', 'debug', 'trace'];
        if (!in_array($logLevel, $levels, true)) {
            throw new ConfigException(
                'LOG_LEVEL must be error, warn, info, debug, or trace, got "' . $logLevel . '"'
            );
        }
        $hostname = Env::setting('HOSTNAME') ?? (gethostname() ?: 'unknown');
        return new self(
            environment: $environment,
            debug: $debug,
            bindAddr: Env::ipAddress('BIND_ADDR', '0.0.0.0'),
            port: Env::port('PORT', 8080),
            logLevel: $logLevel,
            hostname: $hostname,
        );
    }

    public function address(): string
    {
        return $this->bindAddr . ':' . $this->port;
    }
}
