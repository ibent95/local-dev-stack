<?php

declare(strict_types=1);

namespace App\Shared;

/** Normalized incoming HTTP request shared by controllers and middlewares. */
final class Request
{
    /**
     * @param array<string, mixed> $query
     * @param array<string, string> $headers lowercase names
     * @param array<string, string> $cookies
     */
    public function __construct(
        public readonly string $method,
        public readonly string $path,
        public readonly array $query,
        public readonly array $headers,
        public readonly array $cookies,
        public readonly string $body,
        public readonly ?string $remoteAddr,
    ) {
    }

    /** Read a header by name (case-insensitive). */
    public function header(string $name, string $default = ''): string
    {
        $value = $this->headers[strtolower($name)] ?? $default;
        return is_array($value) ? (string) reset($value) : (string) $value;
    }

    /** Read a cookie value, or null when absent. */
    public function cookie(string $name): ?string
    {
        if (!array_key_exists($name, $this->cookies)) {
            return null;
        }
        return (string) $this->cookies[$name];
    }

    /** Read a query string value; empty string when absent or not scalar. */
    public function queryValue(string $name): string
    {
        $value = $this->query[$name] ?? '';
        return is_scalar($value) ? (string) $value : '';
    }

    /**
     * Parse the URL-encoded form body.
     *
     * @return array<string, mixed>
     */
    public function form(): array
    {
        $form = [];
        if (str_starts_with(strtolower($this->header('Content-Type')), 'application/x-www-form-urlencoded')) {
            parse_str($this->body, $form);
        }
        return $form;
    }
}
