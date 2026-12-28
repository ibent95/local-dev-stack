<?php

declare(strict_types=1);

namespace App\Requests;

/** Only name is accepted from the greeting form. */
final class GreetRequest
{
    private function __construct(private readonly string $name)
    {
    }

    /** Trim and validate a name: 1 to 60 characters. */
    public static function validateName(string $value): string
    {
        $name = trim($value);
        if ($name === '') {
            throw new RequestError('Please enter a name.');
        }
        if (mb_strlen($name, 'UTF-8') > 60) {
            throw new RequestError('Please use 60 characters or fewer.');
        }
        return $name;
    }

    /**
     * Validate the submitted form fields.
     *
     * @param array<string|int, mixed> $fields
     */
    public static function fromFields(array $fields): self
    {
        $unknown = [];
        foreach (array_keys($fields) as $key) {
            if ((string) $key !== 'name') {
                $unknown[] = (string) $key;
            }
        }
        sort($unknown);
        if ($unknown !== []) {
            throw new RequestError('unknown field: ' . implode(', ', $unknown));
        }
        $value = $fields['name'] ?? '';
        if (!is_string($value)) {
            throw new RequestError('invalid form');
        }
        return new self(self::validateName($value));
    }

    public function name(): string
    {
        return $this->name;
    }
}
