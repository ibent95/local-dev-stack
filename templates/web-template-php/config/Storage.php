<?php

declare(strict_types=1);

namespace App\Config;

/** STORAGE_* and AWS_* settings: local or S3-compatible backend. */
final class Storage
{
    public function __construct(
        public readonly string $driver,
        public readonly ?string $root = null,
        public readonly ?string $bucket = null,
        public readonly ?string $region = null,
        public readonly ?string $endpoint = null,
        public readonly ?string $accessKey = null,
        public readonly ?string $secretKey = null,
        public readonly ?string $token = null,
    ) {
    }

    private static function validateEndpoint(string $endpoint): void
    {
        $parsed = parse_url($endpoint);
        if (
            $parsed === false ||
            !in_array($parsed['scheme'] ?? '', ['http', 'https'], true) ||
            empty($parsed['host']) ||
            isset($parsed['user']) ||
            isset($parsed['pass']) ||
            isset($parsed['query']) ||
            isset($parsed['fragment'])
        ) {
            throw new ConfigException(
                'AWS_ENDPOINT_URL must be an HTTP(S) URL without credentials, query, or fragment'
            );
        }
    }

    /** Read STORAGE_DRIVER and the matching backend settings. */
    public static function load(): self
    {
        $driver = Env::setting('STORAGE_DRIVER');
        $legacy = Env::setting('STORAGE_DISK');
        if ($driver === null && $legacy !== null) {
            throw new ConfigException('STORAGE_DISK was renamed; set STORAGE_DRIVER to its previous value');
        }
        if ($driver !== null && $legacy !== null && strtolower($driver) !== strtolower($legacy)) {
            throw new ConfigException('STORAGE_DRIVER and legacy STORAGE_DISK disagree; remove STORAGE_DISK');
        }
        $driver = strtolower($driver ?? 'local');
        if ($driver === 'local') {
            return new self(
                driver: 'local',
                root: Env::setting('STORAGE_ROOT') ?? 'data/storage',
            );
        }
        if ($driver === 's3') {
            $bucket = Env::setting('AWS_BUCKET');
            if ($bucket === null) {
                throw new ConfigException('AWS_BUCKET is required for S3 storage');
            }
            $accessKey = Env::setting('AWS_ACCESS_KEY_ID');
            if ($accessKey === null) {
                throw new ConfigException('AWS_ACCESS_KEY_ID is required for S3 storage');
            }
            $secretKey = Env::setting('AWS_SECRET_ACCESS_KEY');
            if ($secretKey === null) {
                throw new ConfigException('AWS_SECRET_ACCESS_KEY is required for S3 storage');
            }
            $endpoint = Env::setting('AWS_ENDPOINT_URL');
            if ($endpoint !== null) {
                self::validateEndpoint($endpoint);
            }
            return new self(
                driver: 's3',
                bucket: $bucket,
                region: Env::setting('AWS_DEFAULT_REGION') ?? 'us-east-1',
                endpoint: $endpoint,
                accessKey: $accessKey,
                secretKey: $secretKey,
                token: Env::setting('AWS_SESSION_TOKEN'),
            );
        }
        throw new ConfigException('STORAGE_DRIVER must be local or s3');
    }
}
