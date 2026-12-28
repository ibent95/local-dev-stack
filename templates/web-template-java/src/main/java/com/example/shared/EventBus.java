package com.example.shared;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;

/** Small in-process event bus for decoupled listeners. */
public final class EventBus {

    private record Entry(int id, String event, Consumer<Object> listener) {
    }

    private static final List<Entry> LISTENERS = new ArrayList<>();
    private static int nextId = 1;

    private EventBus() {
    }

    /** Register listener for event; returns a subscription id. */
    public static synchronized int subscribe(String event, Consumer<Object> listener) {
        int id = nextId++;
        LISTENERS.add(new Entry(id, event, listener));
        return id;
    }

    /** Remove one subscription. */
    public static synchronized void unsubscribe(int id) {
        LISTENERS.removeIf(entry -> entry.id() == id);
    }

    /** Call every listener registered for event. */
    public static void publish(String event, Object payload) {
        List<Entry> snapshot;
        synchronized (EventBus.class) {
            snapshot = List.copyOf(LISTENERS);
        }
        for (Entry entry : snapshot) {
            if (entry.event().equals(event)) {
                entry.listener().accept(payload);
            }
        }
    }
}
