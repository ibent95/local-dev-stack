<?php

declare(strict_types=1);

namespace App\Requests;

/** The redirect may omit name; an empty query is the default page. */
final class GreetQuery
{
    /** @param array<string, mixed> $query */
    public function __construct(private readonly array $query)
    {
    }

    public function validatedName(): ?string
    {
        $value = $this->query['name'] ?? null;
        if (!is_string($value) || trim($value) === '') {
            return null;
        }
        return GreetRequest::validateName($value);
    }
}
