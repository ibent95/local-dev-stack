<?php

declare(strict_types=1);

namespace App\Shared;

/** Small reusable helpers that do not depend on configuration. */
final class Common
{
    private function __construct()
    {
    }

    /** Return a random RFC 4122 version 4 UUID. */
    public static function uuid(): string
    {
        $bytes = random_bytes(16);
        $bytes[6] = chr((ord($bytes[6]) & 0x0f) | 0x40);
        $bytes[8] = chr((ord($bytes[8]) & 0x3f) | 0x80);
        $hex = bin2hex($bytes);
        return sprintf(
            '%s-%s-%s-%s-%s',
            substr($hex, 0, 8),
            substr($hex, 8, 4),
            substr($hex, 12, 4),
            substr($hex, 16, 4),
            substr($hex, 20, 12)
        );
    }

    /** Return a random lowercase hexadecimal code. */
    public static function randomCode(int $bytes = 16): string
    {
        return bin2hex(random_bytes($bytes));
    }
}
