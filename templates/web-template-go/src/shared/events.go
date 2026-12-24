package shared

import "sync"

// EventBus is a small in-process broadcast bus. Publish facts from controllers
// or services and let other parts subscribe. A subscriber that falls behind
// loses the newest events instead of blocking the publisher.
type EventBus[E any] struct {
	mu          sync.Mutex
	capacity    int
	subscribers map[int]chan E
	next        int
}

// NewEventBus builds a bus whose subscribers buffer up to capacity events.
func NewEventBus[E any](capacity int) *EventBus[E] {
	if capacity < 1 {
		capacity = 1
	}
	return &EventBus[E]{capacity: capacity, subscribers: make(map[int]chan E)}
}

// Publish sends event to every subscriber. Publishing with no subscribers is
// not an error.
func (b *EventBus[E]) Publish(event E) {
	b.mu.Lock()
	channels := make([]chan E, 0, len(b.subscribers))
	for _, channel := range b.subscribers {
		channels = append(channels, channel)
	}
	b.mu.Unlock()
	if len(channels) == 0 {
		Utility().Debug("event published with no subscribers")
		return
	}
	for _, channel := range channels {
		select {
		case channel <- event:
		default:
			Utility().Debug("event dropped: subscriber buffer is full")
		}
	}
}

// Subscription receives events from one EventBus. Close it when finished.
type Subscription[E any] struct {
	bus  *EventBus[E]
	id   int
	once sync.Once
	ch   chan E
}

// Subscribe registers a new subscriber.
func (b *EventBus[E]) Subscribe() *Subscription[E] {
	b.mu.Lock()
	defer b.mu.Unlock()
	id := b.next
	b.next++
	channel := make(chan E, b.capacity)
	b.subscribers[id] = channel
	return &Subscription[E]{bus: b, id: id, ch: channel}
}

// Events returns the channel events arrive on.
func (s *Subscription[E]) Events() <-chan E {
	return s.ch
}

// Close removes the subscriber from its bus.
func (s *Subscription[E]) Close() {
	s.once.Do(func() {
		s.bus.mu.Lock()
		delete(s.bus.subscribers, s.id)
		s.bus.mu.Unlock()
	})
}
