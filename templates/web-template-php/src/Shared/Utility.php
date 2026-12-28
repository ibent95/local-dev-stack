<?php

declare(strict_types=1);

namespace App\Shared;

/** Shared helper accessor configured once with the application log level. */
final class Utility
{
    private static ?self $current = null;

    private function __construct(private readonly string $logLevel)
    {
    }

    /** Configure the shared log level. Called by the bootstrap kernel and CLI. */
    public static function configure(string $logLevel): void
    {
        self::$current = new self($logLevel);
    }

    /** Return the configured accessor (falls back to info logging). */
    public static function get(): self
    {
        return self::$current ??= new self('info');
    }

    public function log(): Log
    {
        return new Log($this->logLevel);
    }

    public function http(): Http
    {
        return new Http();
    }

    public function uuid(): string
    {
        return Common::uuid();
    }

    public function randomCode(int $bytes = 16): string
    {
        return Common::randomCode($bytes);
    }

    public function ok(mixed $data, string $message = 'OK'): array
    {
        return Response::ok($data, $message);
    }

    public function created(mixed $data, string $message = 'Created'): array
    {
        return Response::created($data, $message);
    }

    public function error(int $status, string $message): array
    {
        return Response::error($status, $message);
    }

    /** Turn an envelope into a JSON response tuple. */
    public function send(array $envelope): array
    {
        return Response::json($envelope);
    }
}
