//! `dataforge-command-bus` — the single point of passage for user actions.
//!
//! Per `docs/02_ARCHITECTURE.md` §10, every user-initiated action passes
//! through the Command Bus, which:
//!
//! 1. validates that a handler is registered for the action,
//! 2. dispatches to that [`CommandHandler`],
//! 3. unconditionally records the action — reversible or not — in a
//!    [`dataforge_command_log::CommandLog`] audit trail, and
//! 4. for reversible actions, maintains an Undo stack and a Redo stack that
//!    is invalidated by any new command other than Undo/Redo itself.
//!
//! # Relationship to `dataforge-command-log`
//!
//! `dataforge-storage`'s `LocalDocumentStore` already takes an
//! `Arc<dyn CommandLog>` as its own write-ahead durability primitive for
//! per-Document commits (`docs/05_CORE_ENGINE.md` §4). `CommandBus::new`
//! takes one too, at a different grain: it records user-facing actions
//! (which may span zero, one, or many underlying Document commits), not
//! Document-commit sequencing. Whether an application wires the *same*
//! `FileCommandLog` instance into both or keeps them separate is an App
//! Kernel wiring decision (Milestone 6) this crate deliberately does not
//! make — both are valid uses of the same reusable primitive.
//!
//! # Undo/Redo model
//!
//! Undo does not rewrite history: it looks up the inverse of the
//! most-recently-applied reversible command and submits *that* as a brand
//! new logged command (`docs/05_CORE_ENGINE.md` CORE-INVARIANT-015: "history
//! is never rewritten"). Redo re-submits the original. Both push onto the
//! opposite stack, so Undo/Redo compose the way a text editor's do.

#![deny(dead_code)]
#![warn(missing_docs)]
#![warn(unused_imports)]

mod handler;

pub use handler::{CommandHandler, CommandRequest, HandlerOutcome};

use dataforge_command_log::CommandLog;
use dataforge_data_model::error::ValidationError;
use dataforge_data_model::{CommandId, CoreError};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};

/// The result of successfully submitting, undoing, or redoing a command.
#[derive(Debug, Clone)]
pub struct CommandOutcome {
    /// The identifier this command was logged under.
    pub command_id: CommandId,
    /// The handler's own result payload.
    pub result: serde_json::Value,
}

/// One entry on the Undo or Redo stack: the original request that was
/// applied, paired with the inverse the handler supplied for it.
#[derive(Debug, Clone)]
struct UndoEntry {
    original: CommandRequest,
    inverse: CommandRequest,
}

/// The outcome of [`CommandBus::execute_and_log`], typed so that "reversible
/// but no inverse" is unrepresentable here — that combination is rejected
/// with a [`CoreError::Validation`] *before* this type is constructed, so
/// callers never need to unwrap an `Option` they've "already checked."
enum Executed {
    /// The request declared itself `reversible`, and the handler backed
    /// that promise with a genuine inverse.
    Reversible {
        command_id: CommandId,
        inverse: CommandRequest,
        result: serde_json::Value,
    },
    /// The request was not reversible (or the handler's optional inverse,
    /// if any, was not asked for and is discarded).
    Final {
        command_id: CommandId,
        result: serde_json::Value,
    },
}

impl Executed {
    const fn command_id(&self) -> CommandId {
        match self {
            Self::Reversible { command_id, .. } | Self::Final { command_id, .. } => *command_id,
        }
    }

    fn result(&self) -> &serde_json::Value {
        match self {
            Self::Reversible { result, .. } | Self::Final { result, .. } => result,
        }
    }
}

/// Dispatches [`CommandRequest`]s to registered [`CommandHandler`]s,
/// unconditionally auditing every one to a [`CommandLog`], and maintaining
/// Undo/Redo stacks for reversible commands.
pub struct CommandBus {
    log: Arc<dyn CommandLog>,
    handlers: RwLock<BTreeMap<String, Arc<dyn CommandHandler>>>,
    undo_stack: Mutex<Vec<UndoEntry>>,
    redo_stack: Mutex<Vec<UndoEntry>>,
    previous_command_id: Mutex<Option<CommandId>>,
}

impl CommandBus {
    /// Creates a bus backed by `log` for its audit trail.
    #[must_use]
    pub fn new(log: Arc<dyn CommandLog>) -> Self {
        Self {
            log,
            handlers: RwLock::new(BTreeMap::new()),
            undo_stack: Mutex::new(Vec::new()),
            redo_stack: Mutex::new(Vec::new()),
            previous_command_id: Mutex::new(None),
        }
    }

    /// Registers `handler` as the executor for `action`. Registering a
    /// second handler under the same action name replaces the first —
    /// callers own their own action-namespace discipline (there is no
    /// cross-process registry to conflict with).
    pub async fn register_handler(
        &self,
        action: impl Into<String>,
        handler: Arc<dyn CommandHandler>,
    ) {
        self.handlers.write().await.insert(action.into(), handler);
    }

    /// Validates, dispatches, and durably logs `request`. On success, if
    /// `request.reversible` is set, pushes an Undo entry and clears the
    /// Redo stack (CORE-INVARIANT-015: any new command invalidates Redo).
    ///
    /// # Errors
    /// - [`CoreError::Validation`] if no handler is registered for
    ///   `request.action`.
    /// - [`CoreError::Validation`] if `request.reversible` is `true` but the
    ///   handler's [`HandlerOutcome::inverse`] is `None` (CORE-LAW-008).
    /// - Whatever the handler itself returns.
    pub async fn submit(&self, request: CommandRequest) -> Result<CommandOutcome, CoreError> {
        let executed = self.execute_and_log(&request).await?;
        let command_id = executed.command_id();
        let result = executed.result().clone();

        if let Executed::Reversible { inverse, .. } = executed {
            self.redo_stack.lock().await.clear();
            self.undo_stack.lock().await.push(UndoEntry {
                original: request,
                inverse,
            });
        }

        Ok(CommandOutcome { command_id, result })
    }

    /// Undoes the most recently applied reversible command, by submitting
    /// its stored inverse as a fresh logged command. Moves the entry from
    /// the Undo stack to the Redo stack.
    ///
    /// # Errors
    /// [`CoreError::Validation`] if the Undo stack is empty, or anything
    /// the dispatch step can return (in which case the entry is put back,
    /// as though `undo` was never called).
    pub async fn undo(&self) -> Result<CommandOutcome, CoreError> {
        let entry = self.undo_stack.lock().await.pop().ok_or_else(|| {
            CoreError::Validation(
                ValidationError::new("undo stack is empty").with_field("command-bus.undo"),
            )
        })?;

        let executed = match self.execute_and_log(&entry.inverse).await {
            Ok(executed) => executed,
            Err(err) => {
                self.undo_stack.lock().await.push(entry);
                return Err(err);
            }
        };
        let command_id = executed.command_id();
        let result = executed.result().clone();

        self.redo_stack.lock().await.push(entry);
        Ok(CommandOutcome { command_id, result })
    }

    /// Re-applies the most recently undone command, by resubmitting its
    /// original request as a fresh logged command. Moves the entry from the
    /// Redo stack back to the Undo stack.
    ///
    /// # Errors
    /// [`CoreError::Validation`] if the Redo stack is empty, or anything
    /// the dispatch step can return (in which case the entry is put back,
    /// as though `redo` was never called).
    pub async fn redo(&self) -> Result<CommandOutcome, CoreError> {
        let entry = self.redo_stack.lock().await.pop().ok_or_else(|| {
            CoreError::Validation(
                ValidationError::new("redo stack is empty").with_field("command-bus.redo"),
            )
        })?;

        let executed = match self.execute_and_log(&entry.original).await {
            Ok(executed) => executed,
            Err(err) => {
                self.redo_stack.lock().await.push(entry);
                return Err(err);
            }
        };
        let command_id = executed.command_id();
        let result = executed.result().clone();

        self.undo_stack.lock().await.push(entry);
        Ok(CommandOutcome { command_id, result })
    }

    /// `true` if [`Self::undo`] currently has something to do.
    pub async fn can_undo(&self) -> bool {
        !self.undo_stack.lock().await.is_empty()
    }

    /// `true` if [`Self::redo`] currently has something to do.
    pub async fn can_redo(&self) -> bool {
        !self.redo_stack.lock().await.is_empty()
    }

    /// Looks up the handler, runs it, and unconditionally records the
    /// attempt in the Command Log — committed on success, left prepared
    /// (i.e. as though it never happened, on replay) on failure.
    async fn execute_and_log(&self, request: &CommandRequest) -> Result<Executed, CoreError> {
        let handler = self
            .handlers
            .read()
            .await
            .get(&request.action)
            .cloned()
            .ok_or_else(|| {
                CoreError::Validation(
                    ValidationError::new(format!(
                        "no handler registered for action '{}'",
                        request.action
                    ))
                    .with_field("command-bus.action"),
                )
            })?;

        let previous = *self.previous_command_id.lock().await;
        let intent = serde_json::json!({
            "action": request.action,
            "payload": request.payload,
            "reversible": request.reversible,
            "previous_command_id": previous.map(|id| id.to_string()),
        });

        // `expected_parent`: Command Bus operates above Snapshot lineage
        // (that's a Document/Storage-level concept); `None` here is not a
        // narrowing, just "not applicable at this layer".
        let (command_id, _sequence_number) = self.log.append_prepared(intent, None).await?;

        let outcome = handler.execute(&request.payload).await?;

        let executed = match (request.reversible, outcome.inverse) {
            (true, Some(inverse)) => Executed::Reversible {
                command_id,
                inverse,
                result: outcome.result,
            },
            (true, None) => {
                // CORE-LAW-008: a reversible request MUST come back with a
                // real inverse. The prepared log entry is left uncommitted
                // — on replay this attempt is indistinguishable from never
                // having happened.
                return Err(CoreError::Validation(
                    ValidationError::new(format!(
                        "action '{}' was submitted as reversible but its handler returned no inverse",
                        request.action
                    ))
                    .with_field("command-bus.reversible-contract"),
                ));
            }
            (false, _) => Executed::Final {
                command_id,
                result: outcome.result,
            },
        };

        self.log.mark_committed(command_id).await?;
        *self.previous_command_id.lock().await = Some(command_id);

        Ok(executed)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use dataforge_command_log::FileCommandLog;
    use std::sync::atomic::{AtomicI64, Ordering};

    /// A counter handler: `"increment"`/`"decrement"` actions, each the
    /// documented inverse of the other, so undo/redo has an observable
    /// effect to assert against.
    struct CounterHandler {
        value: Arc<AtomicI64>,
    }

    #[async_trait]
    impl CommandHandler for CounterHandler {
        async fn execute(&self, payload: &serde_json::Value) -> Result<HandlerOutcome, CoreError> {
            let by = payload
                .get("by")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(1);
            let action = payload
                .get("kind")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            match action {
                "increment" => {
                    self.value.fetch_add(by, Ordering::SeqCst);
                    let inverse = CommandRequest::new(
                        "counter.decrement",
                        serde_json::json!({"kind": "decrement", "by": by}),
                    )
                    .reversible();
                    Ok(HandlerOutcome::reversible(
                        serde_json::json!({"new_value": self.value.load(Ordering::SeqCst)}),
                        inverse,
                    ))
                }
                "decrement" => {
                    self.value.fetch_sub(by, Ordering::SeqCst);
                    let inverse = CommandRequest::new(
                        "counter.increment",
                        serde_json::json!({"kind": "increment", "by": by}),
                    )
                    .reversible();
                    Ok(HandlerOutcome::reversible(
                        serde_json::json!({"new_value": self.value.load(Ordering::SeqCst)}),
                        inverse,
                    ))
                }
                other => Err(CoreError::Validation(ValidationError::new(format!(
                    "unknown counter action '{other}'"
                )))),
            }
        }
    }

    /// A handler that never supplies an inverse — used to prove the
    /// CORE-LAW-008 contract check.
    struct NoInverseHandler;

    #[async_trait]
    impl CommandHandler for NoInverseHandler {
        async fn execute(&self, _payload: &serde_json::Value) -> Result<HandlerOutcome, CoreError> {
            Ok(HandlerOutcome::irreversible(
                serde_json::json!({"ok": true}),
            ))
        }
    }

    async fn counter_bus() -> (tempfile::TempDir, CommandBus, Arc<AtomicI64>) {
        let dir = tempfile::tempdir().expect("invariant: creating a temp dir never fails in CI");
        let log = FileCommandLog::open(dir.path().join("commands.log"))
            .await
            .expect("invariant: opening a fresh log never fails");
        let bus = CommandBus::new(Arc::new(log));
        let value = Arc::new(AtomicI64::new(0));
        let handler = Arc::new(CounterHandler {
            value: value.clone(),
        });
        bus.register_handler("counter.increment", handler.clone())
            .await;
        bus.register_handler("counter.decrement", handler).await;
        (dir, bus, value)
    }

    fn increment(by: i64) -> CommandRequest {
        CommandRequest::new(
            "counter.increment",
            serde_json::json!({"kind": "increment", "by": by}),
        )
        .reversible()
    }

    #[tokio::test]
    async fn submit_dispatches_to_the_registered_handler() {
        let (_dir, bus, value) = counter_bus().await;
        let outcome = bus.submit(increment(5)).await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 5);
        assert_eq!(outcome.result["new_value"], 5);
    }

    #[tokio::test]
    async fn submit_with_no_registered_handler_fails_closed() {
        let (_dir, bus, _value) = counter_bus().await;
        let result = bus
            .submit(CommandRequest::new(
                "nonexistent.action",
                serde_json::json!({}),
            ))
            .await;
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[tokio::test]
    async fn every_command_is_recorded_in_the_command_log_even_when_irreversible() {
        let dir = tempfile::tempdir().unwrap();
        let log = Arc::new(
            FileCommandLog::open(dir.path().join("commands.log"))
                .await
                .unwrap(),
        );
        let bus = CommandBus::new(log.clone());
        bus.register_handler("noop", Arc::new(NoInverseHandler))
            .await;

        bus.submit(CommandRequest::new("noop", serde_json::json!({})))
            .await
            .unwrap();
        bus.submit(CommandRequest::new("noop", serde_json::json!({})))
            .await
            .unwrap();

        let committed = log.read_committed().await.unwrap();
        assert_eq!(committed.len(), 2);
        assert_eq!(committed[0].intent["action"], "noop");
    }

    #[tokio::test]
    async fn reversible_request_whose_handler_returns_no_inverse_is_rejected() {
        let (_dir, bus, _value) = counter_bus().await;
        bus.register_handler("noop", Arc::new(NoInverseHandler))
            .await;
        let result = bus
            .submit(CommandRequest::new("noop", serde_json::json!({})).reversible())
            .await;
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[tokio::test]
    async fn undo_reverses_the_most_recent_reversible_command() {
        let (_dir, bus, value) = counter_bus().await;
        bus.submit(increment(10)).await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 10);

        bus.undo().await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn redo_reapplies_an_undone_command() {
        let (_dir, bus, value) = counter_bus().await;
        bus.submit(increment(10)).await.unwrap();
        bus.undo().await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 0);

        bus.redo().await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 10);
    }

    #[tokio::test]
    async fn undo_on_an_empty_stack_fails_closed() {
        let (_dir, bus, _value) = counter_bus().await;
        let result = bus.undo().await;
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[tokio::test]
    async fn redo_on_an_empty_stack_fails_closed() {
        let (_dir, bus, _value) = counter_bus().await;
        let result = bus.redo().await;
        assert!(matches!(result, Err(CoreError::Validation(_))));
    }

    #[tokio::test]
    async fn a_new_command_invalidates_the_redo_stack() {
        let (_dir, bus, value) = counter_bus().await;
        bus.submit(increment(1)).await.unwrap();
        bus.undo().await.unwrap();
        assert!(bus.can_redo().await);

        bus.submit(increment(1)).await.unwrap();
        assert!(
            !bus.can_redo().await,
            "a fresh command must clear redo history"
        );
        assert_eq!(value.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn undo_redo_compose_across_multiple_commands() {
        let (_dir, bus, value) = counter_bus().await;
        bus.submit(increment(1)).await.unwrap();
        bus.submit(increment(2)).await.unwrap();
        bus.submit(increment(3)).await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 6);

        bus.undo().await.unwrap();
        bus.undo().await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 1);

        bus.redo().await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 3);

        bus.undo().await.unwrap();
        bus.undo().await.unwrap();
        assert_eq!(value.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn can_undo_and_can_redo_reflect_stack_state() {
        let (_dir, bus, _value) = counter_bus().await;
        assert!(!bus.can_undo().await);
        assert!(!bus.can_redo().await);

        bus.submit(increment(1)).await.unwrap();
        assert!(bus.can_undo().await);
        assert!(!bus.can_redo().await);

        bus.undo().await.unwrap();
        assert!(!bus.can_undo().await);
        assert!(bus.can_redo().await);
    }

    #[tokio::test]
    async fn non_reversible_commands_do_not_participate_in_undo() {
        let (_dir, bus, _value) = counter_bus().await;
        bus.register_handler("noop", Arc::new(NoInverseHandler))
            .await;
        bus.submit(CommandRequest::new("noop", serde_json::json!({})))
            .await
            .unwrap();
        assert!(!bus.can_undo().await);
    }
}
