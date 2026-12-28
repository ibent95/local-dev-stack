"""Small in-process broadcast bus for notifying subscribers without a broker."""

import queue
import threading


class Subscription:
    """Events for one subscriber; iterate it or call ``events()``."""

    def __init__(self, bus: "EventBus", maxsize: int = 64) -> None:
        self._bus = bus
        self._queue: queue.Queue = queue.Queue(maxsize=maxsize)
        self._closed = False

    def events(self):
        """Yield published events until the subscription closes."""
        while not self._closed:
            item = self._queue.get()
            if item is None:
                return
            yield item

    def close(self) -> None:
        """Stop receiving events."""
        if self._closed:
            return
        self._closed = True
        try:
            self._queue.put_nowait(None)
        except queue.Full:
            pass
        self._bus._remove(self)

    def __iter__(self):
        return self.events()


class EventBus:
    """In-process broadcast bus; slow subscribers drop extra events."""

    def __init__(self) -> None:
        self._subscribers: set[Subscription] = set()
        self._lock = threading.Lock()

    def subscribe(self) -> Subscription:
        subscription = Subscription(self)
        with self._lock:
            self._subscribers.add(subscription)
        return subscription

    def publish(self, event: object) -> None:
        with self._lock:
            subscribers = list(self._subscribers)
        for subscription in subscribers:
            try:
                subscription._queue.put_nowait(event)
            except queue.Full:
                pass

    def _remove(self, subscription: Subscription) -> None:
        with self._lock:
            self._subscribers.discard(subscription)
