//! The three event categories from `docs/02_ARCHITECTURE.md` §9, each
//! carrying its own mandated backpressure policy so a caller cannot
//! accidentally build, say, a `DomainEvent` bus with drop-oldest semantics.
//!
//! No concrete event *variants* (e.g. a `WorkflowSaved` case) are defined
//! here yet -- `docs/02_ARCHITECTURE.md` §9 gives examples but no
//! exhaustive enum, and the concepts those examples name (Workflow,
//! Execution, Plugin) don't exist in this workspace yet. Each event type
//! here is a `topic` plus an opaque `payload` -- the same "don't invent the
//! shape before a real producer exists" discipline already applied to
//! `dataforge_command_log::CommandLogEntry::intent`.

use dataforge_common::UtcTimestamp;

use crate::bus::{BackpressurePolicy, EventBus};

macro_rules! define_event_category {
    ($(#[$meta:meta])* $name:ident, $policy:expr) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        pub struct $name {
            /// A stable identifier for the kind of thing that happened
            /// (e.g. `"workflow.saved"`). Not an enum yet -- see module docs.
            pub topic: String,
            /// The event's own data. Opaque JSON; schema owned by whichever
            /// future component publishes events of this `topic`.
            pub payload: serde_json::Value,
            /// When this event was published.
            pub published_at: UtcTimestamp,
        }

        impl $name {
            /// Constructs a new event with the given topic and payload,
            /// stamped with the current time.
            #[must_use]
            pub fn new(topic: impl Into<String>, payload: serde_json::Value) -> Self {
                Self {
                    topic: topic.into(),
                    payload,
                    published_at: UtcTimestamp::now(),
                }
            }

            /// Builds a bus for this event category with its mandated
            /// backpressure policy already applied.
            #[must_use]
            pub fn bus(capacity: usize) -> EventBus<Self> {
                EventBus::new($policy, capacity)
            }
        }
    };
}

define_event_category!(
    /// A fact about something that happened, affecting data integrity or
    /// the audit trail. Blocking backpressure.
    DomainEvent,
    BackpressurePolicy::Blocking
);

define_event_category!(
    /// An attempted Permission/Capability violation. Blocking backpressure.
    SecurityEvent,
    BackpressurePolicy::Blocking
);

define_event_category!(
    /// A metric or health-check result. Drop-oldest backpressure.
    DiagnosticEvent,
    BackpressurePolicy::DropOldest
);

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn domain_event_bus_round_trips_a_published_event() {
        let bus = DomainEvent::bus(4);
        let mut sub = bus.subscribe().await;
        let event = DomainEvent::new("workflow.saved", serde_json::json!({"workflow_id": "abc"}));
        bus.publish(event.clone()).await;
        assert_eq!(sub.recv().await, Some(event));
    }

    #[tokio::test]
    async fn diagnostic_event_bus_is_drop_oldest_by_construction() {
        let bus = DiagnosticEvent::bus(1);
        let _sub = bus.subscribe().await;
        for i in 0..10 {
            let event = DiagnosticEvent::new("core.cache_hit_ratio", serde_json::json!({"i": i}));
            let result =
                tokio::time::timeout(std::time::Duration::from_millis(20), bus.publish(event))
                    .await;
            assert!(result.is_ok());
        }
    }

    #[tokio::test]
    async fn security_event_carries_topic_and_payload() {
        let event = SecurityEvent::new(
            "plugin.capability_denied",
            serde_json::json!({"plugin_id": "com.example.x"}),
        );
        assert_eq!(event.topic, "plugin.capability_denied");
        assert_eq!(event.payload["plugin_id"], "com.example.x");
    }
}
