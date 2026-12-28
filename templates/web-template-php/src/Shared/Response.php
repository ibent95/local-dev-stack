<?php

declare(strict_types=1);

namespace App\Shared;

/** Standard JSON envelopes and plain-text responses as [status, headers, body] tuples. */
final class Response
{
    private function __construct()
    {
    }

    /** Build a success envelope. */
    public static function ok(mixed $data, string $message = 'OK'): array
    {
        return ['status' => 200, 'message' => $message, 'data' => $data];
    }

    /** Build a 201 success envelope. */
    public static function created(mixed $data, string $message = 'Created'): array
    {
        return ['status' => 201, 'message' => $message, 'data' => $data];
    }

    /** Build an error envelope. */
    public static function error(int $status, string $message): array
    {
        return ['status' => $status, 'message' => $message];
    }

    /** Encode an envelope as a JSON response tuple. */
    public static function json(array $envelope, array $headers = []): array
    {
        $status = (int) ($envelope['status'] ?? 200);
        unset($envelope['status']);
        $body = json_encode($envelope, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        return [
            $status,
            array_merge(['Content-Type' => 'application/json; charset=utf-8'], $headers),
            (string) $body,
        ];
    }

    /** Build a plain-text response tuple (body is empty for HEAD). */
    public static function text(int $status, string $body, array $headers = []): array
    {
        return [
            $status,
            array_merge(['Content-Type' => 'text/plain; charset=utf-8'], $headers),
            $body,
        ];
    }

    /** Build an empty response tuple, e.g. for 303 redirects. */
    public static function empty(int $status, array $headers = []): array
    {
        return [$status, $headers, ''];
    }
}
