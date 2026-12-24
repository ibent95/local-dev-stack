package shared

import (
	"testing"
	"time"
)

func TestEventBusSubscribersReceiveEvents(t *testing.T) {
	bus := NewEventBus[int](8)
	subscription := bus.Subscribe()
	defer subscription.Close()
	bus.Publish(7)
	select {
	case value := <-subscription.Events():
		if value != 7 {
			t.Fatalf("unexpected event: %d", value)
		}
	case <-time.After(time.Second):
		t.Fatal("timed out waiting for event")
	}
}

func TestEventBusWithoutSubscribersAndFullBuffer(t *testing.T) {
	bus := NewEventBus[string](1)
	bus.Publish("ignored")

	subscription := bus.Subscribe()
	defer subscription.Close()
	bus.Publish("first")
	bus.Publish("second") // buffer full: dropped, must not block
	select {
	case value := <-subscription.Events():
		if value != "first" {
			t.Fatalf("unexpected event: %q", value)
		}
	case <-time.After(time.Second):
		t.Fatal("timed out waiting for event")
	}
}
