<?php

declare(strict_types=1);

namespace App\Shared;

/** Minimal leveled logger. Lines go to the PHP error log (stderr under FPM). */
final class Log
{
    private const LEVELS = ['error' => 0, 'warn' => 1, 'info' => 2, 'debug' => 3, 'trace' => 4];

    private readonly int $threshold;

    public function __construct(string $level = 'info')
    {
        $this->threshold = self::LEVELS[strtolower($level)] ?? self::LEVELS['info'];
    }

    public function error(string $message, array $fields = []): void
    {
        $this->write('error', $message, $fields);
    }

    public function warn(string $message, array $fields = []): void
    {
        $this->write('warn', $message, $fields);
    }

    public function info(string $message, array $fields = []): void
    {
        $this->write('info', $message, $fields);
    }

    public function debug(string $message, array $fields = []): void
    {
        $this->write('debug', $message, $fields);
    }

    public function trace(string $message, array $fields = []): void
    {
        $this->write('trace', $message, $fields);
    }

    private function write(string $level, string $message, array $fields): void
    {
        if (self::LEVELS[$level] > $this->threshold) {
            return;
        }
        $line = gmdate('Y-m-d\TH:i:s') . 'Z ' . strtoupper($level) . ' ' . $message;
        if ($fields !== []) {
            $line .= ' ' . json_encode($fields, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        }
        error_log($line);
    }
}
