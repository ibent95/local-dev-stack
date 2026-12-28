<?php

declare(strict_types=1);

namespace App\Requests;

/** Invalid client input; controllers map it to an HTTP error response. */
final class RequestError extends \InvalidArgumentException
{
    public function __construct(string $message, public readonly int $status = 400)
    {
        parent::__construct($message);
    }
}
