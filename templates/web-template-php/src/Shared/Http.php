<?php

declare(strict_types=1);

namespace App\Shared;

/** Small cURL HTTP client used by search, OIDC and S3 helpers. */
final class Http
{
    /**
     * Send an HTTP request and return ['status' => int, 'headers' => array, 'body' => string].
     * Transport failures raise RuntimeException; non-2xx responses are returned.
     *
     * @param array<int, string> $headers raw "Name: value" lines
     * @return array{status: int, headers: array<string, string>, body: string}
     */
    public function request(
        string $method,
        string $url,
        ?string $body = null,
        array $headers = [],
        float $timeout = 10.0,
    ): array {
        $handle = curl_init($url);
        if ($handle === false) {
            throw new \RuntimeException('HTTP request failed: cannot initialize cURL');
        }
        $responseHeaders = [];
        $options = [
            CURLOPT_CUSTOMREQUEST => strtoupper($method),
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_FOLLOWLOCATION => false,
            CURLOPT_TIMEOUT_MS => (int) max(1, $timeout * 1000),
            CURLOPT_CONNECTTIMEOUT_MS => (int) max(1, $timeout * 1000),
            CURLOPT_HTTPHEADER => array_merge($headers, ['Expect:']),
            CURLOPT_HEADERFUNCTION => static function ($curl, string $line) use (&$responseHeaders): int {
                $parts = explode(':', $line, 2);
                if (count($parts) === 2) {
                    $responseHeaders[strtolower(trim($parts[0]))] = trim($parts[1]);
                }
                return strlen($line);
            },
        ];
        if ($body !== null) {
            $options[CURLOPT_POSTFIELDS] = $body;
        }
        curl_setopt_array($handle, $options);
        $responseBody = curl_exec($handle);
        if ($responseBody === false) {
            $message = curl_error($handle);
            curl_close($handle);
            throw new \RuntimeException('HTTP request failed: ' . $message);
        }
        $status = (int) curl_getinfo($handle, CURLINFO_RESPONSE_CODE);
        curl_close($handle);
        return [
            'status' => $status,
            'headers' => $responseHeaders,
            'body' => (string) $responseBody,
        ];
    }

    /** Send a GET request and decode the JSON object body. */
    public function getJson(string $url, array $headers = [], float $timeout = 10.0): array
    {
        return $this->decode($this->request('GET', $url, null, $headers, $timeout), $url);
    }

    /** Send a JSON POST request and decode the JSON object body. */
    public function postJson(string $url, array $payload, array $headers = [], float $timeout = 10.0): array
    {
        $body = json_encode($payload, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        $headers[] = 'Content-Type: application/json';
        return $this->decode(
            $this->request('POST', $url, (string) $body, $headers, $timeout),
            $url
        );
    }

    private function decode(array $response, string $url): array
    {
        if ($response['status'] < 200 || $response['status'] >= 300) {
            throw new \RuntimeException('HTTP ' . $response['status'] . ' from ' . $url);
        }
        $decoded = json_decode($response['body'], true);
        if (!is_array($decoded)) {
            throw new \RuntimeException('invalid JSON response from ' . $url);
        }
        return $decoded;
    }
}
