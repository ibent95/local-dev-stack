//! In-process event bus (`tokio::sync::broadcast`).
//!
//! Publish facts from controllers or services and let other parts subscribe.
//! `broadcast` drops the oldest event for a subscriber that falls behind, which
//! is acceptable for notifications: the database stays the source of truth.

use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub struct EventBus<E: Clone + Send + 'static> {
    sender: broadcast::Sender<E>,
}

impl<E: Clone + Send + 'static> EventBus<E> {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(1));
        Self { sender }
    }

    /// Publishing without subscribers is not an error.
    pub fn publish(&self, event: E) {
        if self.sender.send(event).is_err() {
            log::debug!("event published with no subscribers");
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<E> {
        self.sender.subscribe()
    }
}

impl<E: Clone + Send + 'static> Default for EventBus<E> {
    fn default() -> Self {
        Self::new(256)
    }
}

#[cfg(test)]
mod tests {
    use super::EventBus;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum TestEvent {
        Created(u64),
    }

    #[tokio::test]
    async fn subscribers_receive_published_events() {
        let bus = EventBus::new(8);
        let mut receiver = bus.subscribe();
        bus.publish(TestEvent::Created(7));
        assert_eq!(receiver.recv().await.unwrap(), TestEvent::Created(7));
    }
}
