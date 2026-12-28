<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Config\Storage as StorageConfig;
use App\Shared\LocalStorage;
use App\Shared\S3Storage;
use App\Shared\StorageBackend;

/** Build the storage backend: local filesystem or S3-compatible. */
final class Storage
{
    private function __construct()
    {
    }

    public static function create(StorageConfig $config): StorageBackend
    {
        return $config->driver === 's3' ? new S3Storage($config) : new LocalStorage((string) $config->root);
    }
}
