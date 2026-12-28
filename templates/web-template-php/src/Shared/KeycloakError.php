<?php

declare(strict_types=1);

namespace App\Shared;

/** A login failure mapped to an HTTP status by the auth controller. */
final class KeycloakError extends \RuntimeException
{
    public function __construct(public readonly string $kind, string $message)
    {
        parent::__construct($message);
    }

    /** HTTP status for the failure kind. */
    public function status(): int
    {
        return match ($this->kind) {
            'not_found' => 404,
            'flow' => 400,
            'rejected' => 401,
            'forbidden' => 403,
            'unavailable' => 503,
            default => 500,
        };
    }
}
