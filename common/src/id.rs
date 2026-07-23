//! Typed identifiers.

use std::fmt;

use uuid::Uuid;

/// A UUID v7 identifier for a persisted Core Layer entity.
///
/// Per `docs/05_CORE_ENGINE.md` CORE-LAW-023 / CORE-INVARIANT-002, instance
/// IDs for persisted entities are UUID v7 (time-ordered), globally unique.
/// This is the *raw* identifier; domain crates should define typed wrappers
/// over it via [`crate::define_instance_id!`] so that, say, a `DocumentId`
/// and a `SnapshotId` are not interchangeable at the type level (avoids the
/// "primitive obsession" anti-pattern — `docs/17_CODE_STANDARDS.md`
/// CODE-ANTI-009).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct InstanceId(Uuid);

impl InstanceId {
    /// Generates a new, time-ordered `InstanceId`.
    ///
    /// # Panics
    /// This function never panics.
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Wraps an existing UUID without validating its version.
    ///
    /// Used for deserialization and testing. A caller importing an ID from
    /// an external source is responsible for its provenance
    /// (`docs/08_PLATFORM_GOVERNANCE.md` §5.1 treats imported data as
    /// untrusted input).
    #[must_use]
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    /// Returns the underlying [`Uuid`].
    #[must_use]
    pub const fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl Default for InstanceId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for InstanceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// Defines a newtype wrapper over [`InstanceId`] for one specific kind of
/// Core Layer entity.
///
/// # Examples
/// ```
/// dataforge_common::define_instance_id!(
///     /// Identifies a `Document` (see `docs/05_CORE_ENGINE.md` §2.3).
///     DocumentId
/// );
///
/// let a = DocumentId::new();
/// let b = DocumentId::new();
/// assert_ne!(a, b);
/// ```
#[macro_export]
macro_rules! define_instance_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
            serde::Serialize, serde::Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name($crate::InstanceId);

        impl $name {
            /// Generates a new, time-ordered identifier.
            #[must_use]
            pub fn new() -> Self {
                Self($crate::InstanceId::new())
            }

            /// Wraps an existing [`dataforge_common::InstanceId`](InstanceId).
            #[must_use]
            pub const fn from_instance_id(id: $crate::InstanceId) -> Self {
                Self(id)
            }

            /// Returns the underlying [`dataforge_common::InstanceId`](InstanceId).
            #[must_use]
            pub const fn as_instance_id(&self) -> $crate::InstanceId {
                self.0
            }
        }

        impl ::std::default::Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }
    };
}

/// A UUID v5 identifier for a *capability* (deterministic, reverse-domain
/// derived).
///
/// Unlike [`InstanceId`] (time-ordered, unique per *instance*, meaningless
/// to reproduce), a `CapabilityId` identifies a *capability* — an
/// `OperationId`, a `DataType::Custom` id, or a Plugin id — and MUST be
/// identical across independent machines and reinstalls for the same
/// reverse-domain name, with no central coordinator
/// (`docs/06_OPERATION_ENGINE.md` §3.5). This is a deliberate, documented
/// exception to CORE-LAW-023's "instance IDs are UUID v7" rule, not a
/// violation of it: it is a different *class* of identifier for a different
/// *class* of thing (a capability is not an instance created in time).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct CapabilityId(Uuid);

impl CapabilityId {
    /// Derives a `CapabilityId` deterministically from a namespace and a
    /// reverse-domain name (e.g. `"com.example.my-operation"`).
    ///
    /// The same `(namespace, name)` pair always yields the same id, on any
    /// machine, without a central coordinator
    /// (`docs/06_OPERATION_ENGINE.md` §3.5).
    #[must_use]
    pub fn from_reverse_domain(namespace: Uuid, name: &str) -> Self {
        Self(Uuid::new_v5(&namespace, name.as_bytes()))
    }

    /// Wraps an existing UUID without validating its version.
    #[must_use]
    pub const fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    /// Returns the underlying [`Uuid`].
    #[must_use]
    pub const fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for CapabilityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn instance_id_is_unique_across_calls() {
        let a = InstanceId::new();
        let b = InstanceId::new();
        assert_ne!(a, b);
    }

    #[test]
    fn instance_id_v7_orders_by_generation_time() {
        // CORE-LAW-023: UUID v7 is time-ordered. Sleeping across a
        // millisecond boundary makes this a real assertion about ordering
        // rather than an assumption about sub-millisecond tie-breaking.
        let a = InstanceId::new();
        std::thread::sleep(std::time::Duration::from_millis(5));
        let b = InstanceId::new();
        assert!(
            a < b,
            "UUIDv7 IDs generated 5ms apart MUST sort in generation order"
        );
    }

    #[test]
    fn instance_id_round_trips_through_serde_as_the_bare_uuid() {
        let id = InstanceId::new();
        let json = serde_json::to_string(&id).expect("invariant: serializing a UUID never fails");
        // #[serde(transparent)] MUST make this identical to serializing the
        // inner Uuid directly — not wrapped in a {"0": "..."} object.
        let expected = serde_json::to_string(&id.as_uuid())
            .expect("invariant: serializing a UUID never fails");
        assert_eq!(json, expected);
        let round_tripped: InstanceId = serde_json::from_str(&json)
            .expect("invariant: round-tripping our own output never fails");
        assert_eq!(id, round_tripped);
    }

    #[test]
    fn capability_id_is_deterministic() {
        let ns = Uuid::NAMESPACE_URL;
        let a = CapabilityId::from_reverse_domain(ns, "com.example.my-operation");
        let b = CapabilityId::from_reverse_domain(ns, "com.example.my-operation");
        assert_eq!(
            a, b,
            "same (namespace, name) MUST yield the same CapabilityId"
        );
    }

    #[test]
    fn capability_id_differs_by_name() {
        let ns = Uuid::NAMESPACE_URL;
        let a = CapabilityId::from_reverse_domain(ns, "com.example.op-a");
        let b = CapabilityId::from_reverse_domain(ns, "com.example.op-b");
        assert_ne!(a, b);
    }

    define_instance_id!(
        /// Test-only entity id used solely to exercise the macro.
        TestEntityId
    );

    #[test]
    fn define_instance_id_macro_produces_a_distinct_usable_type() {
        let a = TestEntityId::new();
        let b = TestEntityId::new();
        assert_ne!(a, b);
        assert_eq!(a, a);

        // Exercise every method the macro generates, not just `new`/`PartialEq`.
        let raw: InstanceId = a.as_instance_id();
        let rebuilt = TestEntityId::from_instance_id(raw);
        assert_eq!(a, rebuilt);
        assert_eq!(a.to_string(), raw.to_string());
        assert_ne!(TestEntityId::default(), TestEntityId::default());
    }
}
