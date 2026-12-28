<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Shared\Request;

/** SAPI glue: capture the request from PHP globals, run the kernel, send output. */
final class Server
{
    private function __construct()
    {
    }

    /** Entry point for public/index.php. */
    public static function run(): void
    {
        try {
            $kernel = Kernel::boot();
        } catch (\Throwable $error) {
            error_log(gmdate('Y-m-d\TH:i:s') . 'Z ERROR startup failed: ' . $error->getMessage());
            http_response_code(500);
            header('Content-Type: text/plain; charset=utf-8');
            if (($_SERVER['REQUEST_METHOD'] ?? 'GET') !== 'HEAD') {
                echo 'internal server error';
            }
            return;
        }
        $request = self::capture();
        $response = $kernel->handle($request);
        self::send($response, $request->method);
    }

    /** Build a normalized Request from PHP superglobals. */
    public static function capture(): Request
    {
        $requestUri = (string) ($_SERVER['REQUEST_URI'] ?? '/');
        $rawPath = parse_url($requestUri, PHP_URL_PATH);
        $path = rawurldecode(is_string($rawPath) && $rawPath !== '' ? $rawPath : '/');
        $queryString = parse_url($requestUri, PHP_URL_QUERY);
        $query = [];
        if (is_string($queryString) && $queryString !== '') {
            parse_str($queryString, $query);
        }

        $headers = [];
        foreach ($_SERVER as $key => $value) {
            if (!is_string($key) || !is_string($value)) {
                continue;
            }
            if (str_starts_with($key, 'HTTP_')) {
                $name = strtolower(str_replace('_', '-', substr($key, 5)));
                $headers[$name] = $value;
            }
        }
        foreach (['CONTENT_TYPE' => 'content-type', 'CONTENT_LENGTH' => 'content-length'] as $serverKey => $headerName) {
            if (isset($_SERVER[$serverKey]) && is_string($_SERVER[$serverKey]) && $_SERVER[$serverKey] !== '') {
                $headers[$headerName] = $_SERVER[$serverKey];
            }
        }

        $cookies = [];
        foreach ($_COOKIE as $name => $value) {
            if (is_string($name) && is_string($value)) {
                $cookies[$name] = $value;
            }
        }

        $body = @file_get_contents('php://input');
        $remoteAddr = isset($_SERVER['REMOTE_ADDR']) && is_string($_SERVER['REMOTE_ADDR'])
            ? $_SERVER['REMOTE_ADDR']
            : null;

        return new Request(
            method: strtoupper((string) ($_SERVER['REQUEST_METHOD'] ?? 'GET')),
            path: $path,
            query: $query,
            headers: $headers,
            cookies: $cookies,
            body: $body === false ? '' : $body,
            remoteAddr: $remoteAddr,
        );
    }

    /**
     * Send a response tuple to the client.
     *
     * @param array{0: int, 1: array<string, mixed>, 2: string} $response
     */
    public static function send(array $response, string $method = 'GET'): void
    {
        [$status, $headers, $body] = $response;
        http_response_code((int) $status);
        $hasLength = false;
        foreach ($headers as $name => $value) {
            if (strtolower((string) $name) === 'content-length') {
                $hasLength = true;
            }
            if (is_array($value)) {
                foreach ($value as $item) {
                    header($name . ': ' . $item, false);
                }
            } else {
                header($name . ': ' . $value);
            }
        }
        if (!$hasLength) {
            header('Content-Length: ' . strlen($body));
        }
        if (strtoupper($method) !== 'HEAD') {
            echo $body;
        }
    }
}
