<?php

declare(strict_types=1);

namespace App\Config;

/** MEILISEARCH_* settings: optional full-text search. */
final class Search
{
    public function __construct(
        public readonly string $url,
        public readonly string $masterKey,
        public readonly string $index,
    ) {
    }

    private static function validateUrl(string $value): string
    {
        if (preg_match('/\s/', $value) === 1) {
            throw new ConfigException(
                'MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment'
            );
        }
        $parsed = parse_url($value);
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
                'MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment'
            );
        }
        return rtrim($value, '/');
    }

    private static function validIndex(string $index): bool
    {
        return preg_match('/^[A-Za-z0-9_-]{1,64}$/', $index) === 1;
    }

    /** Read MEILISEARCH_*; null when search is not configured. */
    public static function load(): ?self
    {
        $rawUrl = Env::setting('MEILISEARCH_URL');
        $key = Env::setting('MEILISEARCH_MASTER_KEY');
        $index = Env::setting('MEILISEARCH_INDEX');
        if ($rawUrl === null && $key === null) {
            if ($index !== null) {
                throw new ConfigException(
                    'MEILISEARCH_INDEX requires MEILISEARCH_URL and MEILISEARCH_MASTER_KEY'
                );
            }
            return null;
        }
        if ($rawUrl === null || $key === null) {
            throw new ConfigException('MEILISEARCH_URL and MEILISEARCH_MASTER_KEY must be set together');
        }
        $url = self::validateUrl($rawUrl);
        if (trim($key) === '') {
            throw new ConfigException('MEILISEARCH_MASTER_KEY must not be blank');
        }
        $index = $index ?? 'documents';
        if (!self::validIndex($index)) {
            throw new ConfigException(
                'MEILISEARCH_INDEX must use 1-64 ASCII letters, digits, hyphens, or underscores'
            );
        }
        return new self(url: $url, masterKey: $key, index: $index);
    }
}
