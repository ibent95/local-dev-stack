<?php

declare(strict_types=1);

namespace App\Shared;

/** Object storage contract: relative key in, bytes out. */
interface StorageBackend
{
    /** Store bytes under key. */
    public function put(string $key, string $content, string $contentType = 'application/octet-stream'): void;

    /** Return the stored bytes; throws StorageError when missing. */
    public function get(string $key): string;

    /** Delete key (idempotent). */
    public function delete(string $key): void;
}
