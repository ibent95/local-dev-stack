<?php

declare(strict_types=1);

/*
 * Front controller. nginx sends every non-static request here
 * (see configs/php-app/nginx.conf).
 */
require __DIR__ . '/../bootstrap/autoload.php';

App\Bootstrap\Server::run();
