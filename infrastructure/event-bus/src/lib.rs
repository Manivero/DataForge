//! `dataforge-event-bus` -- decentralized pub/sub for facts that happened
//! elsewhere in the system.
//!
//! Implements `docs/02_ARCHITECTURE.md` §9: three event categories
//! (`DomainEvent`, `SecurityEvent`, `DiagnosticEvent`), each with its
//! mandated backpressure policy, over a generic `EventBus` engine.
//!
//! Per `docs/02_ARCHITECTURE.md` PRINCIPLE-008, this crate (Infrastructure)
//! depends on no more than the Core Layer (`dataforge-common`).

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod bus;
mod events;

pub use bus::{BackpressurePolicy, EventBus, EventSubscription};
pub use events::{DiagnosticEvent, DomainEvent, SecurityEvent};
