<?php

declare(strict_types=1);

namespace App\Shared;

use App\Config\Storage as StorageConfig;

/** S3-compatible path-style object storage with AWS Signature Version 4. */
final class S3Storage implements StorageBackend
{
    private readonly string $endpoint;

    public function __construct(private readonly StorageConfig $config)
    {
        $endpoint = $config->endpoint ?? 'https://s3.' . $config->region . '.amazonaws.com';
        $this->endpoint = rtrim($endpoint, '/');
    }

    private static function validateKey(string $key): void
    {
        if ($key === '' || strlen($key) > 1024) {
            throw new StorageError('object key must be 1 to 1024 bytes');
        }
        if (str_starts_with($key, '/') || str_contains($key, '\\') || preg_match('/[\x00-\x1f\x7f]/', $key) === 1) {
            throw new StorageError('object key must be a relative name without control characters');
        }
        foreach (explode('/', $key) as $segment) {
            if ($segment === '' || $segment === '.' || $segment === '..') {
                throw new StorageError('object key must not contain empty, ".", or ".." segments');
            }
        }
    }

    private static function encodeKey(string $key): string
    {
        return implode('/', array_map('rawurlencode', explode('/', $key)));
    }

    private static function sign(
        string $secretKey,
        string $date,
        string $region,
        string $stringToSign,
    ): string {
        $kDate = hash_hmac('sha256', $date, 'AWS4' . $secretKey, true);
        $kRegion = hash_hmac('sha256', $region, $kDate, true);
        $kService = hash_hmac('sha256', 's3', $kRegion, true);
        $kSigning = hash_hmac('sha256', 'aws4_request', $kService, true);
        return hash_hmac('sha256', $stringToSign, $kSigning);
    }

    /**
     * Signed request to endpoint/bucket/key.
     *
     * @return array{status: int, body: string}
     */
    private function request(string $method, string $key, ?string $body = null): array
    {
        self::validateKey($key);
        $parsed = parse_url($this->endpoint);
        if ($parsed === false || empty($parsed['host'])) {
            throw new StorageError('S3 endpoint is not a valid URL');
        }
        $host = $parsed['host'] . (isset($parsed['port']) ? ':' . $parsed['port'] : '');
        $prefix = rtrim((string) ($parsed['path'] ?? ''), '/');
        $canonicalUri = $prefix . '/' . rawurlencode((string) $this->config->bucket) . '/' . self::encodeKey($key);
        $url = $this->endpoint . $canonicalUri;
        $now = gmdate('Ymd\THis\Z');
        $date = substr($now, 0, 8);
        $payloadHash = hash('sha256', $body ?? '');
        $region = (string) $this->config->region;

        $headers = [
            'host' => $host,
            'x-amz-content-sha256' => $payloadHash,
            'x-amz-date' => $now,
        ];
        if ($this->config->token !== null && $this->config->token !== '') {
            $headers['x-amz-security-token'] = $this->config->token;
        }
        if ($body !== null) {
            $headers['content-type'] = 'application/octet-stream';
        }
        ksort($headers);
        $canonicalHeaders = '';
        foreach ($headers as $name => $value) {
            $canonicalHeaders .= $name . ':' . trim($value) . "\n";
        }
        $signedHeaders = implode(';', array_keys($headers));
        $canonicalRequest = $method . "\n" . $canonicalUri . "\n\n" . $canonicalHeaders . "\n"
            . $signedHeaders . "\n" . $payloadHash;
        $scope = $date . '/' . $region . '/s3/aws4_request';
        $stringToSign = "AWS4-HMAC-SHA256\n" . $now . "\n" . $scope . "\n"
            . hash('sha256', $canonicalRequest);
        $signature = self::sign((string) $this->config->secretKey, $date, $region, $stringToSign);
        $authorization = sprintf(
            'AWS4-HMAC-SHA256 Credential=%s/%s, SignedHeaders=%s, Signature=%s',
            $this->config->accessKey,
            $scope,
            $signedHeaders,
            $signature
        );

        $headerLines = ['Host: ' . $host, 'Expect:'];
        foreach ($headers as $name => $value) {
            if ($name !== 'host') {
                $headerLines[] = $name . ': ' . $value;
            }
        }
        $headerLines[] = 'Authorization: ' . $authorization;

        $handle = curl_init($url);
        if ($handle === false) {
            throw new StorageError('S3 request failed: cannot initialize cURL');
        }
        $options = [
            CURLOPT_CUSTOMREQUEST => $method,
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_FOLLOWLOCATION => false,
            CURLOPT_TIMEOUT => 30,
            CURLOPT_CONNECTTIMEOUT => 10,
            CURLOPT_HTTPHEADER => $headerLines,
        ];
        if ($body !== null) {
            $options[CURLOPT_POSTFIELDS] = $body;
        }
        curl_setopt_array($handle, $options);
        $response = curl_exec($handle);
        if ($response === false) {
            $message = curl_error($handle);
            curl_close($handle);
            throw new StorageError('S3 request failed: ' . $message);
        }
        $status = (int) curl_getinfo($handle, CURLINFO_RESPONSE_CODE);
        curl_close($handle);
        return ['status' => $status, 'body' => (string) $response];
    }

    private static function fail(string $action, string $key, array $response): StorageError
    {
        $excerpt = substr(trim($response['body']), 0, 300);
        return new StorageError(
            'S3 ' . $action . ' ' . $key . ' returned ' . $response['status']
            . ($excerpt !== '' ? ': ' . $excerpt : '')
        );
    }

    public function put(string $key, string $content, string $contentType = 'application/octet-stream'): void
    {
        $response = $this->request('PUT', $key, $content);
        if ($response['status'] < 200 || $response['status'] >= 300) {
            throw self::fail('put', $key, $response);
        }
    }

    public function get(string $key): string
    {
        $response = $this->request('GET', $key);
        if ($response['status'] !== 200) {
            throw self::fail('get', $key, $response);
        }
        return $response['body'];
    }

    public function delete(string $key): void
    {
        $response = $this->request('DELETE', $key);
        if (
            ($response['status'] < 200 || $response['status'] >= 300) &&
            $response['status'] !== 404
        ) {
            throw self::fail('delete', $key, $response);
        }
    }
}
