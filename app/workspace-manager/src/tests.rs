#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use dataforge_settings::{SettingDeclaration, SettingsLayer, SettingsResolver, TargetScope};
use dataforge_workspace_service::{CoreError, PreviousSession, WorkspaceService};
use serde_json::json;

use super::*;

fn ws_root(tmp: &tempfile::TempDir) -> PathBuf {
    tmp.path().join("ws")
}

fn live(manager: &WorkspaceManager) -> usize {
    manager.inner.counters.live.load(Ordering::SeqCst)
}

fn high_water(manager: &WorkspaceManager) -> usize {
    manager.inner.counters.high_water.load(Ordering::SeqCst)
}

async fn registry_len(manager: &WorkspaceManager) -> usize {
    manager.inner.registry.lock().await.len()
}

/// Everything in the folder that holds a section's persisted state.
fn section_files(root: &Path) -> Vec<PathBuf> {
    let dir = root.join(".dataforge").join("sessions");
    std::fs::read_dir(dir)
        .map(|entries| entries.map(|e| e.unwrap().path()).collect())
        .unwrap_or_default()
}

fn declaration() -> SettingDeclaration {
    SettingDeclaration::new("editor.tab_size", json!(4), |v| {
        v.as_u64().is_some_and(|n| (1..=16).contains(&n))
    })
}

// ----------------------------------------------------- identity / registry

#[tokio::test]
async fn opening_an_open_workspace_returns_the_same_handle() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let created = manager.create(ws_root(&tmp)).await.unwrap();
    let opened = manager.open(ws_root(&tmp)).await.unwrap();
    assert!(created.same_as(&opened));
    assert_eq!(manager.open_count().await, 1);
    assert_eq!(live(&manager), 1);
}

#[tokio::test]
async fn different_spellings_of_one_root_share_one_workspace() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let a = manager.create(ws_root(&tmp)).await.unwrap();
    // `ws/../ws` resolves to the same folder.
    let roundabout = ws_root(&tmp).join("..").join("ws");
    let b = manager.open(&roundabout).await.unwrap();
    assert!(a.same_as(&b));
    assert!(manager.is_open(&roundabout).await.unwrap());
    assert_eq!(live(&manager), 1);
}

#[cfg(unix)]
#[tokio::test]
async fn a_symlink_to_an_open_workspace_shares_it() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let a = manager.create(ws_root(&tmp)).await.unwrap();
    let alias = tmp.path().join("alias");
    std::os::unix::fs::symlink(ws_root(&tmp), &alias).unwrap();
    let b = manager.open(&alias).await.unwrap();
    assert!(a.same_as(&b));
    assert_eq!(high_water(&manager), 1);
}

#[tokio::test]
async fn different_workspaces_are_open_together_and_independent() {
    // FR-004.
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let a = manager.create(tmp.path().join("a")).await.unwrap();
    let b = manager.create(tmp.path().join("b")).await.unwrap();
    assert!(!a.same_as(&b));
    assert_eq!(manager.open_count().await, 2);
    assert_eq!(live(&manager), 2);

    a.write()
        .await
        .checkpoint("layout", 1, json!({"w": 1}))
        .await
        .unwrap();
    assert!(a.read().await.section("layout").is_some());
    assert!(b.read().await.section("layout").is_none());
    assert_ne!(a.read().await.id(), b.read().await.id());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_opens_share_one_workspace() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let first = manager.create(ws_root(&tmp)).await.unwrap();
    assert!(matches!(
        manager.release(first).await,
        Release::Closed(CloseOutcome::Clean)
    ));

    let root = ws_root(&tmp);
    let tasks: Vec<_> = (0..24)
        .map(|_| {
            let manager = manager.clone();
            let root = root.clone();
            tokio::spawn(async move { manager.open(&root).await.unwrap() })
        })
        .collect();
    let mut handles = Vec::new();
    for task in tasks {
        handles.push(task.await.unwrap());
    }
    assert!(handles.iter().all(|h| h.same_as(&handles[0])));
    assert_eq!(high_water(&manager), 1, "two live Workspaces for one root");
    assert_eq!(manager.open_count().await, 1);
}

#[tokio::test]
async fn opening_a_missing_path_reports_only_the_error_kind() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let missing = tmp.path().join("nowhere");
    let err = manager.open(&missing).await.unwrap_err();
    assert!(
        matches!(
            err,
            WorkspaceManagerError::PathUnresolvable(std::io::ErrorKind::NotFound)
        ),
        "{err:?}"
    );
    assert!(!err.to_string().contains("nowhere"), "path leaked: {err}");
    let err = manager.is_open(&missing).await.unwrap_err();
    assert!(matches!(err, WorkspaceManagerError::PathUnresolvable(_)));
}

#[tokio::test]
async fn a_failed_open_registers_nothing_and_can_be_retried() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let not_a_workspace = tmp.path().join("plain");
    std::fs::create_dir(&not_a_workspace).unwrap();

    for _ in 0..2 {
        let err = manager.open(&not_a_workspace).await.unwrap_err();
        assert!(
            matches!(err, WorkspaceManagerError::Workspace(_)),
            "{err:?}"
        );
        assert_eq!(
            registry_len(&manager).await,
            0,
            "a failed open left an entry"
        );
        assert!(!manager.is_open(&not_a_workspace).await.unwrap());
    }
    assert_eq!(manager.open_count().await, 0);
    assert_eq!(live(&manager), 0);
}

// ------------------------------------------------------------------ create

#[tokio::test]
async fn create_registers_the_workspace_as_open_and_new() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();
    assert!(manager.is_open(ws_root(&tmp)).await.unwrap());
    assert!(matches!(
        handle.read().await.previous_session(),
        PreviousSession::FirstRun
    ));
}

#[tokio::test]
async fn creating_where_a_workspace_exists_fails_and_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let first = manager.create(ws_root(&tmp)).await.unwrap();
    let id = first.read().await.id();

    let err = manager.create(ws_root(&tmp)).await.unwrap_err();
    assert!(
        matches!(err, WorkspaceManagerError::Workspace(_)),
        "{err:?}"
    );
    assert_eq!(manager.open_count().await, 1);
    assert_eq!(live(&manager), 1);
    assert_eq!(first.read().await.id(), id);
}

#[tokio::test]
async fn a_stale_registration_is_refused_and_never_clobbers_the_replacement() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let manager = WorkspaceManager::new();
    let old = manager.create(&root).await.unwrap();
    let old_id = old.read().await.id();

    // The folder is deleted while open and a new Workspace is made in its place.
    std::fs::remove_dir_all(&root).unwrap();
    let err = manager.create(&root).await.unwrap_err();
    assert!(
        matches!(err, WorkspaceManagerError::AlreadyRegistered),
        "{err:?}"
    );
    assert_eq!(
        live(&manager),
        1,
        "the refused workspace must not stay alive"
    );

    // Releasing the old handle must not stamp its identity over the new one.
    let outcome = manager.release(old).await;
    assert!(
        matches!(
            outcome,
            Release::Closed(CloseOutcome::MarkerNotWritten(CoreError::Conflict(_)))
        ),
        "{outcome:?}"
    );
    let reopened = manager.open(&root).await.unwrap();
    assert_ne!(reopened.read().await.id(), old_id);
}

// ----------------------------------------------------------------- release

#[tokio::test]
async fn the_last_release_closes_cleanly_and_a_reopen_reports_it() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();

    let outcome = manager.release(handle).await;
    assert!(
        matches!(outcome, Release::Closed(CloseOutcome::Clean)),
        "{outcome:?}"
    );
    assert_eq!(manager.open_count().await, 0);
    assert_eq!(registry_len(&manager).await, 0);
    assert_eq!(live(&manager), 0);

    let reopened = manager.open(ws_root(&tmp)).await.unwrap();
    assert!(matches!(
        reopened.read().await.previous_session(),
        PreviousSession::Clean
    ));
}

#[tokio::test]
async fn release_while_others_hold_the_workspace_keeps_it_open() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let a = manager.create(ws_root(&tmp)).await.unwrap();
    let id = a.read().await.id();
    let b = a.clone();
    let c = a.clone();

    assert!(matches!(
        manager.release(a).await,
        Release::StillOpen { holders: 2 }
    ));
    assert!(matches!(
        manager.release(b).await,
        Release::StillOpen { holders: 1 }
    ));
    assert_eq!(manager.open_count().await, 1);
    assert_eq!(live(&manager), 1);
    assert_eq!(
        c.read().await.id(),
        id,
        "still usable by the remaining holder"
    );
    assert!(matches!(
        manager.release(c).await,
        Release::Closed(CloseOutcome::Clean)
    ));
}

#[tokio::test]
async fn release_counts_openers_still_waiting_on_the_entry() {
    // A caller mid-`open` holds the registry cell without yet holding a handle;
    // closing underneath it would hand it a closed Workspace.
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();
    let in_flight = {
        let registry = manager.inner.registry.lock().await;
        Arc::clone(registry.values().next().unwrap())
    };

    // Only the in-flight opener is "another holder" here, so exactly 1.
    assert!(matches!(
        manager.release(handle).await,
        Release::StillOpen { holders: 1 }
    ));
    // Now a second handle *and* the in-flight opener: exactly 2.
    let again = manager.open(ws_root(&tmp)).await.unwrap();
    let extra = again.clone();
    assert!(matches!(
        manager.release(again).await,
        Release::StillOpen { holders: 2 }
    ));
    drop(extra);
    drop(in_flight);
    assert_eq!(manager.open_count().await, 1);
    assert_eq!(live(&manager), 1);
}

#[tokio::test]
async fn a_handle_from_another_manager_is_not_registered_here() {
    let tmp = tempfile::tempdir().unwrap();
    let mine = WorkspaceManager::new();
    let theirs = WorkspaceManager::new();
    let foreign = theirs.create(tmp.path().join("theirs")).await.unwrap();

    assert!(matches!(
        mine.release(foreign.clone()).await,
        Release::NotRegistered
    ));
    // Their Workspace is untouched.
    assert_eq!(theirs.open_count().await, 1);
    assert_eq!(live(&theirs), 1);
    assert!(matches!(
        theirs.release(foreign).await,
        Release::Closed(CloseOutcome::Clean)
    ));
}

#[tokio::test]
async fn a_workspace_that_is_never_released_is_reported_as_crashed() {
    let tmp = tempfile::tempdir().unwrap();
    let session;
    {
        let manager = WorkspaceManager::new();
        let handle = manager.create(ws_root(&tmp)).await.unwrap();
        session = handle.read().await.session_id();
    } // manager and handle dropped here without a release
    let manager = WorkspaceManager::new();
    let handle = manager.open(ws_root(&tmp)).await.unwrap();
    let guard = handle.read().await;
    assert!(
        matches!(
            guard.previous_session(),
            PreviousSession::Crashed { session_id, .. } if *session_id == session
        ),
        "{:?}",
        guard.previous_session()
    );
}

#[tokio::test]
async fn a_failed_close_still_removes_the_workspace_and_says_so() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let manager = WorkspaceManager::new();
    let handle = manager.create(&root).await.unwrap();
    std::fs::remove_dir_all(root.join(".dataforge")).unwrap();

    let outcome = manager.release(handle).await;
    assert!(
        matches!(outcome, Release::Closed(CloseOutcome::MarkerNotWritten(_))),
        "{outcome:?}"
    );
    assert_eq!(manager.open_count().await, 0);
    assert_eq!(registry_len(&manager).await, 0);
    assert_eq!(live(&manager), 0);
}

#[tokio::test]
async fn a_workspace_still_referenced_elsewhere_is_dropped_without_a_marker() {
    // Unreachable through the manager, so build the situation directly.
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let workspace = WorkspaceService::new().create(ws_root(&tmp)).await.unwrap();
    let handle = manager.inner.wrap(workspace);
    let stray = Arc::clone(&handle.slot);

    let outcome = close_slot(handle.slot).await;
    assert!(
        matches!(outcome, CloseOutcome::StillReferenced),
        "{outcome:?}"
    );
    drop(stray);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_replacement_never_overlaps_the_teardown_of_the_old_workspace() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let manager = WorkspaceManager::new();
    let handle = manager.create(&root).await.unwrap();
    // Make the old Workspace slow to tear down, so a release that let go of the
    // registry early would let a replacement be built beside it.
    manager
        .inner
        .counters
        .drop_delay_ms
        .store(200, Ordering::SeqCst);

    let releasing = {
        let manager = manager.clone();
        tokio::spawn(async move { manager.release(handle).await })
    };
    tokio::time::sleep(Duration::from_millis(50)).await;
    let replacement = manager.open(&root).await.unwrap();
    let outcome = releasing.await.unwrap();
    manager
        .inner
        .counters
        .drop_delay_ms
        .store(0, Ordering::SeqCst);

    assert!(
        matches!(outcome, Release::Closed(CloseOutcome::Clean)),
        "{outcome:?}"
    );
    assert_eq!(
        high_water(&manager),
        1,
        "old and new Workspace were alive together"
    );
    // And the clean-shutdown marker was written before the replacement read it.
    assert!(matches!(
        replacement.read().await.previous_session(),
        PreviousSession::Clean
    ));
}

#[tokio::test]
async fn debug_output_never_waits_on_the_workspace_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();
    let _writer = handle.write().await;
    let text = format!("{handle:?} {manager:?}");
    assert!(text.contains("holders"), "{text}");
}

// -------------------------------------------------------- recovery summary

#[tokio::test]
async fn no_summary_for_a_new_or_cleanly_closed_workspace() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();
    assert_eq!(handle.recovery_summary().await, None);
    manager.release(handle).await;
    let reopened = manager.open(ws_root(&tmp)).await.unwrap();
    assert_eq!(reopened.recovery_summary().await, None);
}

#[tokio::test]
async fn a_crash_summary_separates_fresh_state_from_older_state() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);

    // Session 1 ends cleanly, leaving an older section and a Project behind.
    let manager = WorkspaceManager::new();
    let one = manager.create(&root).await.unwrap();
    one.write()
        .await
        .checkpoint("a_old", 1, json!(1))
        .await
        .unwrap();
    let project = one.write().await.add_project("p.dfproject").await.unwrap();
    manager.release(one).await;

    // Session 2 checkpoints more, then crashes.
    let two = manager.open(&root).await.unwrap();
    two.write()
        .await
        .checkpoint("b_fresh", 1, json!(2))
        .await
        .unwrap();
    let crashed = two.read().await.session_id();
    drop((two, manager));

    let manager = WorkspaceManager::new();
    let three = manager.open(&root).await.unwrap();
    let summary = three.recovery_summary().await.expect("session 2 crashed");
    assert_eq!(summary.crashed_session, crashed);
    assert_eq!(
        summary.sections,
        [
            RecoveredSection {
                name: "a_old".into(),
                from_crashed_session: false
            },
            RecoveredSection {
                name: "b_fresh".into(),
                from_crashed_session: true
            },
        ]
    );
    assert!(summary.issues.is_empty());
    assert_eq!(summary.projects, [project]);
}

#[tokio::test]
async fn a_crash_summary_lists_state_that_could_not_be_restored() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    {
        let manager = WorkspaceManager::new();
        let handle = manager.create(&root).await.unwrap();
        let mut ws = handle.write().await;
        ws.checkpoint("good", 1, json!(1)).await.unwrap();
        ws.checkpoint("bad", 1, json!(2)).await.unwrap();
    } // crash

    let files = section_files(&root);
    assert_eq!(files.len(), 2);
    let bad = files
        .iter()
        .find(|p| p.to_string_lossy().contains("bad"))
        .unwrap();
    std::fs::write(bad, b"garbage").unwrap();

    let manager = WorkspaceManager::new();
    let handle = manager.open(&root).await.unwrap();
    let summary = handle.recovery_summary().await.unwrap();
    assert_eq!(summary.issues.len(), 1);
    assert_eq!(
        summary
            .sections
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>(),
        ["good"]
    );
}

// ---------------------------------------------------------------- settings

#[tokio::test]
async fn a_new_workspace_has_an_empty_settings_layer() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();
    assert_eq!(
        handle.load_settings_layer().await.unwrap(),
        SettingsLayer::empty()
    );
}

#[tokio::test]
async fn a_settings_layer_survives_closing_and_reopening() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();
    let mut layer = SettingsLayer::empty();
    layer.set("editor.tab_size", json!(8));
    handle.save_settings_layer(&layer).await.unwrap();
    manager.release(handle).await;

    let reopened = manager.open(ws_root(&tmp)).await.unwrap();
    assert_eq!(reopened.load_settings_layer().await.unwrap(), layer);
}

#[tokio::test]
async fn a_resolver_round_trips_its_workspace_layer_through_the_workspace() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();

    let mut first = SettingsResolver::new();
    first.declare(declaration());
    first.load_workspace_layer(handle.load_settings_layer().await.unwrap());
    assert_eq!(first.resolve("editor.tab_size").unwrap().value, json!(4));
    first
        .set(TargetScope::Workspace, "editor.tab_size", json!(2))
        .unwrap();
    handle
        .save_settings_layer(first.workspace_layer().unwrap())
        .await
        .unwrap();

    // A different resolver, as after a restart, sees the saved override.
    let mut second = SettingsResolver::new();
    second.declare(declaration());
    second.load_workspace_layer(handle.load_settings_layer().await.unwrap());
    let resolved = second.resolve("editor.tab_size").unwrap();
    assert_eq!(resolved.value, json!(2));
    assert_eq!(resolved.source, Some(TargetScope::Workspace));
}

#[tokio::test]
async fn a_damaged_settings_document_is_reported_and_left_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let manager = WorkspaceManager::new();
    let handle = manager.create(&root).await.unwrap();
    let mut layer = SettingsLayer::empty();
    layer.set("editor.tab_size", json!(8));
    handle.save_settings_layer(&layer).await.unwrap();

    let file = root.join(".dataforge").join("settings.json");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace('8', "9")).unwrap();
    let before = std::fs::read(&file).unwrap();

    let err = handle.load_settings_layer().await.unwrap_err();
    assert!(
        matches!(
            err,
            WorkspaceManagerError::Workspace(CoreError::Integrity(_))
        ),
        "{err:?}"
    );
    assert_eq!(
        std::fs::read(&file).unwrap(),
        before,
        "must not be repaired"
    );
}

#[tokio::test]
async fn settings_from_an_unknown_schema_are_refused_not_guessed_at() {
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();
    handle
        .read()
        .await
        .save_settings(SETTINGS_SCHEMA_VERSION + 1, json!({}))
        .await
        .unwrap();

    let err = handle.load_settings_layer().await.unwrap_err();
    assert!(
        matches!(
            err,
            WorkspaceManagerError::SettingsSchemaUnsupported { supported, found }
                if supported == SETTINGS_SCHEMA_VERSION && found == SETTINGS_SCHEMA_VERSION + 1
        ),
        "{err:?}"
    );
}

#[tokio::test]
async fn saving_settings_does_not_wait_for_readers() {
    // Saving writes a file beside the Workspace, so it needs only a shared lock.
    let tmp = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new();
    let handle = manager.create(ws_root(&tmp)).await.unwrap();
    let _reader = handle.read().await;

    let saved = tokio::time::timeout(
        Duration::from_secs(5),
        handle.save_settings_layer(&SettingsLayer::empty()),
    )
    .await;
    assert!(saved.expect("save waited for a reader").is_ok());
}
