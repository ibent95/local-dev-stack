<?php

declare(strict_types=1);

namespace App\Shared;

use App\Config\Search as SearchConfig;

/** Meilisearch client: index setup, document indexing and search. */
final class SearchService
{
    public function __construct(
        private readonly SearchConfig $config,
        private readonly Http $http,
        private readonly float $timeout = 10.0,
    ) {
    }

    private function headers(): array
    {
        return ['Authorization: Bearer ' . $this->config->masterKey];
    }

    private function indexUrl(): string
    {
        return $this->config->url . '/indexes/' . rawurlencode($this->config->index);
    }

    private function request(string $method, string $url, ?string $body = null): array
    {
        $headers = $this->headers();
        if ($body !== null) {
            $headers[] = 'Content-Type: application/json';
        }
        try {
            return $this->http->request($method, $url, $body, $headers, $this->timeout);
        } catch (\RuntimeException $error) {
            throw new SearchError('Meilisearch request failed: ' . $error->getMessage());
        }
    }

    /** Create the configured index with primary key id when it does not exist. */
    public function ensureIndex(): void
    {
        $response = $this->request('GET', $this->indexUrl());
        if ($response['status'] === 200) {
            return;
        }
        if ($response['status'] !== 404) {
            throw new SearchError('Meilisearch index lookup returned ' . $response['status']);
        }
        $body = (string) json_encode(['uid' => $this->config->index, 'primaryKey' => 'id']);
        $created = $this->request('POST', $this->config->url . '/indexes', $body);
        if ($created['status'] !== 200 && $created['status'] !== 201 && $created['status'] !== 202) {
            throw new SearchError('Meilisearch index creation returned ' . $created['status']);
        }
    }

    /** Add or replace one document. */
    public function indexDocument(array $document): void
    {
        $body = (string) json_encode($document, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        $response = $this->request(
            'POST',
            $this->indexUrl() . '/documents?primaryKey=id',
            $body
        );
        if ($response['status'] !== 200 && $response['status'] !== 202) {
            throw new SearchError('Meilisearch document indexing returned ' . $response['status']);
        }
    }

    /** Delete one document by id. */
    public function deleteDocument(string $id): void
    {
        $response = $this->request(
            'DELETE',
            $this->indexUrl() . '/documents/' . rawurlencode($id)
        );
        if ($response['status'] !== 200 && $response['status'] !== 202) {
            throw new SearchError('Meilisearch document deletion returned ' . $response['status']);
        }
    }

    /** Search the index and return the hit documents. */
    public function search(string $query, int $limit = 20): array
    {
        if ($limit < 1 || $limit > 1000) {
            throw new \InvalidArgumentException('limit must be from 1 to 1000');
        }
        $body = (string) json_encode(['q' => $query, 'limit' => $limit], JSON_UNESCAPED_UNICODE);
        $response = $this->request('POST', $this->indexUrl() . '/search', $body);
        if ($response['status'] !== 200) {
            throw new SearchError('Meilisearch search returned ' . $response['status']);
        }
        $decoded = json_decode($response['body'], true);
        if (!is_array($decoded) || !is_array($decoded['hits'] ?? null)) {
            throw new SearchError('Meilisearch search returned invalid JSON');
        }
        return $decoded['hits'];
    }
}
