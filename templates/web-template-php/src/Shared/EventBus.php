<?php

declare(strict_types=1);

namespace App\Shared;

/** Small in-process event bus for decoupled listeners within one request. */
final class EventBus
{
    /** @var array<int, array{event: string, listener: callable}> */
    private static array $listeners = [];

    private static int $nextId = 1;

    private function __construct()
    {
    }

    /** Register listener for event; returns a subscription id. */
    public static function subscribe(string $event, callable $listener): int
    {
        $id = self::$nextId++;
        self::$listeners[$id] = ['event' => $event, 'listener' => $listener];
        return $id;
    }

    /** Remove one subscription. */
    public static function unsubscribe(int $id): void
    {
        unset(self::$listeners[$id]);
    }

    /** Call every listener registered for event. */
    public static function publish(string $event, mixed $payload = null): void
    {
        foreach (self::$listeners as $entry) {
            if ($entry['event'] === $event) {
                ($entry['listener'])($payload);
            }
        }
    }
}
