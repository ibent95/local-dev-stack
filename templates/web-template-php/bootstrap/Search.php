<?php

declare(strict_types=1);

namespace App\Bootstrap;

use App\Config\Search as SearchConfig;
use App\Shared\Http;
use App\Shared\SearchService;

/** Build the optional Meilisearch service and ensure its index exists. */
final class Search
{
    private function __construct()
    {
    }

    public static function create(?SearchConfig $config, Http $http): ?SearchService
    {
        if ($config === null) {
            return null;
        }
        $search = new SearchService($config, $http, 10.0);
        $search->ensureIndex();
        return $search;
    }
}
