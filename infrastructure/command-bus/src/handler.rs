//! The handler contract Command Bus dispatches to.

use async_trait::async_trait;
use dataforge_data_model::CoreError;

/// A user action submitted to the [`crate::CommandBus`].
///
/// Matches `docs/02_ARCHITECTURE.md` §10's `Command` shape (`action` here is
/// the doc's "тип действия"). `reversible` is the caller's *declaration* of
/// intent; the [`CommandHandler`] that actually executes the action must
/// back that declaration with a real inverse, or the bus treats it as a
/// contract violation (`docs/05_CORE_ENGINE.md` CORE-LAW-008: "A reversible
/// Command declares and preserves its inverse; irreversibility is explicit
/// before Commit").
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandRequest {
    /// A stable identifier for the kind of action (e.g. `"counter.increment"`).
    pub action: String,
    /// The action's parameters. Opaque JSON — this crate has no notion of
    /// what any particular action *does*; only [`CommandHandler`]
    /// implementations do.
    pub payload: serde_json::Value,
    /// Whether the caller expects this action to be undoable.
    pub reversible: bool,
}

impl CommandRequest {
    /// Constructs a non-reversible request.
    #[must_use]
    pub fn new(action: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            action: action.into(),
            payload,
            reversible: false,
        }
    }

    /// Marks this request as reversible (builder-style). The registered
    /// [`CommandHandler`] MUST then return `Some` inverse from
    /// [`CommandHandler::execute`], or the bus rejects the whole command.
    #[must_use]
    pub const fn reversible(mut self) -> Self {
        self.reversible = true;
        self
    }
}

/// What a [`CommandHandler`] returns after successfully applying a command.
#[derive(Debug, Clone)]
pub struct HandlerOutcome {
    /// The action's own result, for the caller.
    pub result: serde_json::Value,
    /// The command that would undo this one, if the request declared
    /// itself `reversible`. Per CORE-LAW-008, a handler MUST supply this
    /// whenever the incoming request was reversible — returning `None` for
    /// a request that declared `reversible: true` is a contract violation
    /// the bus rejects (see [`crate::CommandBus::submit`]).
    pub inverse: Option<CommandRequest>,
}

impl HandlerOutcome {
    /// An outcome with no inverse (for a non-reversible action).
    #[must_use]
    pub const fn irreversible(result: serde_json::Value) -> Self {
        Self {
            result,
            inverse: None,
        }
    }

    /// An outcome carrying its inverse.
    #[must_use]
    pub const fn reversible(result: serde_json::Value, inverse: CommandRequest) -> Self {
        Self {
            result,
            inverse: Some(inverse),
        }
    }
}

/// Executes one kind of action, registered under a [`CommandRequest::action`]
/// name with a [`crate::CommandBus`].
///
/// Per `docs/02_ARCHITECTURE.md` §10, the Command Bus itself does not know
/// what any action *does* — it validates, dispatches, and durably records;
/// the domain effect lives entirely in the handler. In this milestone,
/// handlers are test doubles; real ones arrive with the Service Layer
/// (Milestone 6+).
#[async_trait]
pub trait CommandHandler: Send + Sync {
    /// Applies `payload` and returns the outcome.
    ///
    /// # Errors
    /// Any domain-specific failure, as a typed [`CoreError`].
    async fn execute(&self, payload: &serde_json::Value) -> Result<HandlerOutcome, CoreError>;
}
