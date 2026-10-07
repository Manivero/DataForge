//! The generic pub/sub engine behind `DomainEvent`, `SecurityEvent`, and
//! `DiagnosticEvent`.

use tokio::sync::{broadcast, mpsc};

/// How a bus behaves when a subscriber's queue is full.
///
/// Per `docs/02_ARCHITECTURE.md` §9: blocking delivery for `SecurityEvent`
/// and `DomainEvent` (publisher waits if the queue is full); non-blocking
/// drop-oldest for `DiagnosticEvent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackpressurePolicy {
    /// `publish` waits until every subscriber has room. Used for
    /// `DomainEvent`/`SecurityEvent` — losing one of these silently would
    /// be losing part of the audit/integrity story.
    Blocking,
    /// `publish` never waits; a full subscriber queue evicts its oldest
    /// entry instead. Used for `DiagnosticEvent`.
    DropOldest,
}

/// A handle a subscriber uses to receive events, independent of which
/// backpressure policy the bus was built with.
///
/// Consuming a subscription is the subscriber's own task — this is what
/// makes delivery happen "on the subscriber's own thread, never the
/// publisher's" (`docs/02_ARCHITECTURE.md` §9): `EventBus::publish` only
/// ever writes into a channel; it never invokes subscriber code directly.
pub enum EventSubscription<E> {
    /// Backing a `BackpressurePolicy::Blocking` bus.
    Mpsc(mpsc::Receiver<E>),
    /// Backing a `BackpressurePolicy::DropOldest` bus.
    Broadcast(broadcast::Receiver<E>),
}

impl<E: Clone + Send + 'static> EventSubscription<E> {
    /// Waits for the next event. Returns `None` once every `EventBus`
    /// handle to this bus has been dropped.
    ///
    /// On a `DropOldest` subscription, a burst of dropped-for-being-old
    /// events is transparently skipped over here — the caller just
    /// receives the next event that *is* still available.
    pub async fn recv(&mut self) -> Option<E> {
        match self {
            Self::Mpsc(rx) => rx.recv().await,
            Self::Broadcast(rx) => loop {
                match rx.recv().await {
                    Ok(event) => return Some(event),
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return None,
                }
            },
        }
    }
}

enum BusInner<E> {
    Blocking {
        capacity: usize,
        subscribers: tokio::sync::Mutex<Vec<mpsc::Sender<E>>>,
    },
    DropOldest {
        sender: broadcast::Sender<E>,
    },
}

/// A pub/sub bus for one event category.
///
/// `docs/02_ARCHITECTURE.md` §9 describes *one* Event Bus carrying three
/// event categories with different backpressure needs; this crate models
/// that as one `EventBus<E>` instance per category (each event type's
/// `bus()` constructor bakes in the category's mandated policy) rather than
/// one instance multiplexing three policies internally.
///
/// Ordering: FIFO within one bus for a single publisher. Construct via
/// `DomainEvent::bus`, `SecurityEvent::bus`, or `DiagnosticEvent::bus` so
/// the policy can never be picked wrong for a category.
pub struct EventBus<E> {
    inner: BusInner<E>,
}

impl<E: Clone + Send + 'static> EventBus<E> {
    pub(crate) fn new(policy: BackpressurePolicy, capacity: usize) -> Self {
        let inner = match policy {
            BackpressurePolicy::Blocking => BusInner::Blocking {
                capacity,
                subscribers: tokio::sync::Mutex::new(Vec::new()),
            },
            BackpressurePolicy::DropOldest => {
                let (sender, _receiver) = broadcast::channel(capacity.max(1));
                BusInner::DropOldest { sender }
            }
        };
        Self { inner }
    }

    /// Registers a new subscriber, returning a handle it uses to receive
    /// every event published *after* this call. Per-subscriber, not
    /// global: one slow subscriber cannot starve another.
    pub async fn subscribe(&self) -> EventSubscription<E> {
        match &self.inner {
            BusInner::Blocking {
                capacity,
                subscribers,
            } => {
                let (tx, rx) = mpsc::channel(*capacity);
                subscribers.lock().await.push(tx);
                EventSubscription::Mpsc(rx)
            }
            BusInner::DropOldest { sender } => EventSubscription::Broadcast(sender.subscribe()),
        }
    }

    /// Publishes `event` to every current subscriber.
    ///
    /// On `Blocking`, awaits until *every* subscriber has room. A dropped
    /// subscriber is silently pruned rather than causing an error. On
    /// `DropOldest`, never waits.
    pub async fn publish(&self, event: E) {
        match &self.inner {
            BusInner::Blocking { subscribers, .. } => {
                let mut subs = subscribers.lock().await;
                subs.retain(|tx| !tx.is_closed());
                for tx in subs.iter() {
                    // A full channel makes this `.await` pending until the
                    // subscriber drains it — that IS the blocking
                    // backpressure policy, not a bug to work around.
                    let _ = tx.send(event.clone()).await;
                }
            }
            BusInner::DropOldest { sender } => {
                let _ = sender.send(event);
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn blocking_bus_delivers_in_order_to_a_single_subscriber() {
        let bus: EventBus<u32> = EventBus::new(BackpressurePolicy::Blocking, 8);
        let mut sub = bus.subscribe().await;
        for i in 0..5 {
            bus.publish(i).await;
        }
        for i in 0..5 {
            assert_eq!(sub.recv().await, Some(i));
        }
    }

    #[tokio::test]
    async fn blocking_bus_fans_out_to_multiple_subscribers() {
        let bus: EventBus<&'static str> = EventBus::new(BackpressurePolicy::Blocking, 8);
        let mut a = bus.subscribe().await;
        let mut b = bus.subscribe().await;
        bus.publish("hello").await;
        assert_eq!(a.recv().await, Some("hello"));
        assert_eq!(b.recv().await, Some("hello"));
    }

    #[tokio::test]
    async fn blocking_bus_backpressures_the_publisher_when_a_subscriber_is_full() {
        let bus: EventBus<u32> = EventBus::new(BackpressurePolicy::Blocking, 1);
        let mut sub = bus.subscribe().await;
        bus.publish(1).await; // fills the capacity-1 channel

        // A second publish must block while the channel stays full. Timing
        // it out CANCELS (drops) that specific send attempt -- the value 2
        // is never delivered by this attempt, it is simply abandoned.
        let result = tokio::time::timeout(Duration::from_millis(50), bus.publish(2)).await;
        assert!(
            result.is_err(),
            "publish MUST block while the subscriber's queue is full"
        );

        // Draining frees a slot. A *fresh* publish (not the cancelled one)
        // must now succeed promptly.
        assert_eq!(sub.recv().await, Some(1));
        let result = tokio::time::timeout(Duration::from_millis(50), bus.publish(2)).await;
        assert!(
            result.is_ok(),
            "publish must succeed once a subscriber has drained a slot"
        );
        assert_eq!(sub.recv().await, Some(2));
    }

    #[tokio::test]
    async fn blocking_bus_publish_does_not_error_with_zero_subscribers() {
        let bus: EventBus<u32> = EventBus::new(BackpressurePolicy::Blocking, 4);
        bus.publish(1).await;
    }

    #[tokio::test]
    async fn drop_oldest_bus_never_blocks_the_publisher_even_when_full() {
        let bus: EventBus<u32> = EventBus::new(BackpressurePolicy::DropOldest, 2);
        let mut sub = bus.subscribe().await;
        for i in 0..100 {
            let result = tokio::time::timeout(Duration::from_millis(50), bus.publish(i)).await;
            assert!(result.is_ok(), "DropOldest publish MUST NOT block");
        }
        let received = sub.recv().await;
        assert!(received.is_some());
        assert!(received.unwrap() >= 90);
    }

    #[tokio::test]
    async fn drop_oldest_bus_publish_does_not_error_with_zero_subscribers() {
        let bus: EventBus<u32> = EventBus::new(BackpressurePolicy::DropOldest, 4);
        bus.publish(1).await;
    }

    #[tokio::test]
    async fn a_dropped_subscriber_does_not_stall_future_publishes_on_a_blocking_bus() {
        let bus: EventBus<u32> = EventBus::new(BackpressurePolicy::Blocking, 1);
        {
            let sub = bus.subscribe().await;
            drop(sub);
        }
        let result = tokio::time::timeout(Duration::from_millis(200), bus.publish(1)).await;
        assert!(
            result.is_ok(),
            "a dropped subscriber must be pruned, not silently block publishers forever"
        );
    }

    #[tokio::test]
    async fn subscribing_after_a_publish_does_not_see_the_earlier_event() {
        let bus: EventBus<u32> = EventBus::new(BackpressurePolicy::Blocking, 8);
        bus.publish(1).await;
        let mut late_sub = bus.subscribe().await;
        bus.publish(2).await;
        assert_eq!(late_sub.recv().await, Some(2));
    }
}
