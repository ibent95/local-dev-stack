<?php

declare(strict_types=1);

namespace App\Shared;

/** Shared cache contract: bytes in, bytes out, optional TTL in seconds. */
interface CacheBackend
{
    /** Return the stored bytes, or null when missing or expired. */
    public function get(string $key): ?string;

    /** Store bytes with an optional TTL in seconds. */
    public function set(string $key, string $value, ?int $ttlSeconds = null): void;

    /** Delete a key (idempotent). */
    public function delete(string $key): void;

    /** Delete key only when its stored value equals value. */
    public function deleteIfValue(string $key, string $value): bool;
}
