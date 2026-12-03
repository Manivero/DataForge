#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::json;

use super::*;

// ---------------------------------------------------------------- helpers

fn state_dir(root: &Path) -> PathBuf {
    root.join(STATE_DIR)
}

fn manifest_file(root: &Path) -> PathBuf {
    state_dir(root).join(MANIFEST_FILE)
}

fn section_file(root: &Path, name: &str) -> PathBuf {
    state_dir(root)
        .join(SESSIONS_DIR)
        .join(format!("{name}{SECTION_SUFFIX}"))
}

fn ws_root(tmp: &tempfile::TempDir) -> PathBuf {
    tmp.path().join("ws")
}

async fn create(root: &Path) -> Workspace {
    WorkspaceService::new().create(root).await.unwrap()
}

async fn reopen(root: &Path) -> Workspace {
    WorkspaceService::new().open(root).await.unwrap()
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Rewrites the manifest's JSON payload through `f`, re-sealing it correctly
/// (so the digest is valid and only the *content* is hostile).
async fn mutate_manifest(
    root: &Path,
    schema_version: Option<u32>,
    f: impl FnOnce(&mut serde_json::Value),
) {
    let path = manifest_file(root);
    let file = sealed::read_file(&path).await.unwrap();
    let mut payload = file.payload;
    f(&mut payload);
    sealed::write_file(
        &path,
        schema_version.unwrap_or(file.schema_version),
        payload,
    )
    .await
    .unwrap();
}

/// A way of making a manifest hostile while keeping its seal valid.
type Mutation = Box<dyn FnOnce(&mut serde_json::Value)>;

/// Flips bytes inside a file without fixing its digest: plain corruption.
fn tamper(path: &Path, from: &str, to: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(from), "tamper pattern {from:?} not in file");
    std::fs::write(path, text.replace(from, to)).unwrap();
}

// ------------------------------------------------------- create / open

#[tokio::test]
async fn a_created_workspace_reopens_with_the_same_identity() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let ws = create(&root).await;
    let (id, created_at) = (ws.id(), ws.created_at());
    assert_eq!(*ws.previous_session(), PreviousSession::FirstRun);
    assert_eq!(ws.root(), root);
    ws.close().await.unwrap();

    let reopened = reopen(&root).await;
    assert_eq!(reopened.id(), id);
    assert_eq!(reopened.created_at(), created_at);
    assert_eq!(*reopened.previous_session(), PreviousSession::Clean);
    assert!(reopened.projects().is_empty());
    assert!(reopened.restore_issues().is_empty());
}

#[tokio::test]
async fn create_lays_out_the_state_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    drop(create(&root).await);
    assert!(manifest_file(&root).is_file());
    assert!(state_dir(&root).join("sessions").is_dir());
    assert_eq!(
        names_in(&state_dir(&root)),
        vec!["sessions", "workspace.manifest"]
    );
}

#[tokio::test]
async fn create_works_in_a_populated_directory_and_leaves_it_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    std::fs::create_dir_all(root.join("existing-project")).unwrap();
    std::fs::write(root.join("notes.txt"), b"mine").unwrap();

    drop(create(&root).await);
    assert_eq!(std::fs::read(root.join("notes.txt")).unwrap(), b"mine");
    assert!(root.join("existing-project").is_dir());
}

#[tokio::test]
async fn create_makes_missing_parent_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("a").join("b").join("c");
    drop(create(&root).await);
    assert!(manifest_file(&root).is_file());
}

#[tokio::test]
async fn create_never_overwrites_an_existing_workspace() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    let id = ws.id();
    ws.add_project("p.dfproject").await.unwrap();
    ws.close().await.unwrap();

    let err = WorkspaceService::new().create(&root).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    let ws = reopen(&root).await;
    assert_eq!(ws.id(), id, "original must be untouched");
    assert_eq!(ws.projects().len(), 1);
}

#[tokio::test]
async fn create_refuses_a_path_that_is_a_file() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("file");
    std::fs::write(&path, b"x").unwrap();
    let err = WorkspaceService::new().create(&path).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    assert_eq!(std::fs::read(&path).unwrap(), b"x");
}

#[tokio::test]
async fn simultaneous_creates_have_exactly_one_winner() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let svc = WorkspaceService::new();
    let (a, b) = tokio::join!(svc.create(&root), svc.create(&root));
    let outcomes = [a.is_ok(), b.is_ok()];
    assert_eq!(outcomes.iter().filter(|ok| **ok).count(), 1, "{outcomes:?}");
    let loser = if a.is_ok() { b } else { a };
    assert!(matches!(loser.unwrap_err(), CoreError::Validation(_)));
}

#[tokio::test]
async fn a_failed_create_cleans_up_so_a_retry_is_not_blocked() {
    // Root did not exist: create made it, so the whole thing goes.
    let tmp = tempfile::tempdir().unwrap();
    let fresh = tmp.path().join("fresh");
    let err = Workspace::create_inner(&fresh, true).await.unwrap_err();
    assert!(matches!(err, CoreError::Storage(_)), "got {err:?}");
    assert!(!fresh.exists(), "a directory create made is removed");
    drop(create(&fresh).await);

    // Root pre-existed with the user's files: only our state dir goes.
    let existing = tmp.path().join("existing");
    std::fs::create_dir_all(&existing).unwrap();
    std::fs::write(existing.join("keep.txt"), b"precious").unwrap();
    Workspace::create_inner(&existing, true).await.unwrap_err();
    assert_eq!(names_in(&existing), vec!["keep.txt"]);
    drop(create(&existing).await);
    assert!(manifest_file(&existing).is_file());
}

#[tokio::test]
async fn open_rejects_what_is_not_a_workspace_without_side_effects() {
    let tmp = tempfile::tempdir().unwrap();

    let empty = tmp.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let err = WorkspaceService::new().open(&empty).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    assert!(names_in(&empty).is_empty(), "open must not create anything");

    let err = WorkspaceService::new()
        .open(tmp.path().join("nope"))
        .await
        .unwrap_err();
    assert!(
        matches!(err, CoreError::Storage(StorageError::NotFound { .. })),
        "got {err:?}"
    );

    let file = tmp.path().join("file");
    std::fs::write(&file, b"x").unwrap();
    let err = WorkspaceService::new().open(&file).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
}

#[tokio::test]
async fn errors_never_contain_filesystem_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let secret = tmp.path().join("very-secret-user-dir");
    let missing = WorkspaceService::new().open(&secret).await.unwrap_err();
    std::fs::create_dir_all(&secret).unwrap();
    let not_ws = WorkspaceService::new().open(&secret).await.unwrap_err();
    let mut ws = create(&tmp.path().join("ws")).await;
    let outside = ws
        .add_project(tmp.path().join("elsewhere"))
        .await
        .unwrap_err();
    for err in [missing, not_ws, outside] {
        let text = format!("{err} / {err:?}");
        assert!(
            !text.contains("very-secret-user-dir"),
            "path leaked: {text}"
        );
        assert!(!text.contains("elsewhere"), "path leaked: {text}");
    }
}

// -------------------------------------------- sessions and crash detection

#[tokio::test]
async fn an_orderly_close_is_reported_as_clean_and_each_session_has_its_own_id() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let first = create(&root).await;
    let s1 = first.session_id();
    first.close().await.unwrap();

    let second = reopen(&root).await;
    let s2 = second.session_id();
    assert_eq!(*second.previous_session(), PreviousSession::Clean);
    assert_ne!(s1, s2);
    second.close().await.unwrap();

    let third = reopen(&root).await;
    assert_ne!(third.session_id(), s2);
    assert_ne!(third.session_id(), s1);
}

#[tokio::test]
async fn closing_never_overwrites_a_workspace_that_replaced_this_one() {
    // The folder is deleted while the Workspace is open, and a *different*
    // Workspace is created in its place. The old handle's `close` rewrites the
    // manifest from its own in-memory copy, so without a check it would stamp
    // the old identity over the new Workspace.
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let old = create(&root).await;
    std::fs::remove_dir_all(&root).unwrap();
    let new = create(&root).await;
    let new_id = new.id();
    assert_ne!(old.id(), new_id);
    drop(new);
    let before = std::fs::read(manifest_file(&root)).unwrap();

    let err = old.close().await.unwrap_err();
    assert!(matches!(err, CoreError::Conflict(_)), "{err:?}");
    assert_eq!(
        std::fs::read(manifest_file(&root)).unwrap(),
        before,
        "the replacement's manifest must be left exactly as it was"
    );
    assert_eq!(reopen(&root).await.id(), new_id);
}

#[tokio::test]
async fn project_changes_never_overwrite_a_workspace_that_replaced_this_one() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut old = create(&root).await;
    let registered = old.add_project("kept.dfproject").await.unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    let replacement = create(&root).await;
    let new_id = replacement.id();
    drop(replacement);
    let before = std::fs::read(manifest_file(&root)).unwrap();

    let err = old.add_project("added.dfproject").await.unwrap_err();
    assert!(matches!(err, CoreError::Conflict(_)), "add: {err:?}");
    let err = old.remove_project(&registered).await.unwrap_err();
    assert!(matches!(err, CoreError::Conflict(_)), "remove: {err:?}");

    assert_eq!(std::fs::read(manifest_file(&root)).unwrap(), before);
    assert_eq!(reopen(&root).await.id(), new_id);
    // The failed changes left the old handle's own view untouched, too.
    assert_eq!(old.projects(), [registered]);
}

#[tokio::test]
async fn closing_does_not_repair_a_damaged_manifest_from_memory() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let ws = create(&root).await;
    tamper(&manifest_file(&root), "workspace_id", "workspace_ix");
    let before = std::fs::read(manifest_file(&root)).unwrap();

    let err = ws.close().await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "{err:?}");
    assert_eq!(
        std::fs::read(manifest_file(&root)).unwrap(),
        before,
        "an integrity failure is reported, not papered over"
    );
}

#[tokio::test]
async fn dropping_without_closing_is_reported_as_a_crash_naming_the_dead_session() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);

    // Even the very first session can crash.
    let first = create(&root).await;
    let s1 = first.session_id();
    drop(first);
    let second = reopen(&root).await;
    assert!(
        matches!(second.previous_session(), PreviousSession::Crashed { session_id, .. } if *session_id == s1),
        "got {:?}",
        second.previous_session()
    );

    // ...and so can a later one; the report always names the *latest* dead one.
    let s2 = second.session_id();
    drop(second);
    let third = reopen(&root).await;
    assert!(
        matches!(third.previous_session(), PreviousSession::Crashed { session_id, .. } if *session_id == s2),
        "got {:?}",
        third.previous_session()
    );
}

#[tokio::test]
async fn crash_status_is_not_sticky() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    drop(create(&root).await);

    let recovered = reopen(&root).await;
    assert!(matches!(
        recovered.previous_session(),
        PreviousSession::Crashed { .. }
    ));
    recovered.close().await.unwrap();

    assert_eq!(
        *reopen(&root).await.previous_session(),
        PreviousSession::Clean
    );
}

// ------------------------------------------------------------- projects

#[tokio::test]
async fn projects_persist_in_order_across_restarts() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    let b = ws.add_project("team/b.dfproject").await.unwrap();
    let a = ws.add_project("a.dfproject").await.unwrap();
    assert_eq!(
        ws.projects(),
        [b.clone(), a.clone()],
        "insertion order, not sorted"
    );
    ws.close().await.unwrap();

    let ws = reopen(&root).await;
    assert_eq!(ws.projects(), [b.clone(), a]);
    assert_eq!(ws.project_path(&b), root.join("team").join("b.dfproject"));
}

#[tokio::test]
async fn adding_an_already_registered_project_is_a_no_op_that_rewrites_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    let first = ws.add_project("p.dfproject").await.unwrap();
    let before = std::fs::read(manifest_file(&root)).unwrap();

    // Different spellings of the same location collapse to one reference.
    let again = ws.add_project("./p.dfproject").await.unwrap();
    assert_eq!(again, first);
    assert_eq!(ws.projects().len(), 1);
    assert_eq!(std::fs::read(manifest_file(&root)).unwrap(), before);
}

#[cfg(unix)]
#[tokio::test]
async fn an_absolute_path_inside_the_root_is_stored_relative() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    let r = ws
        .add_project(root.join("team").join("p.dfproject"))
        .await
        .unwrap();
    assert_eq!(r.as_str(), "team/p.dfproject");
    // Nothing absolute reaches the disk (PRJ-LAW-011).
    let on_disk = std::fs::read_to_string(manifest_file(&root)).unwrap();
    assert!(!on_disk.contains(tmp.path().to_str().unwrap()), "{on_disk}");
}

#[tokio::test]
async fn a_project_outside_the_root_must_be_given_relative_and_is_then_allowed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    let err = ws
        .add_project(tmp.path().join("elsewhere").join("p"))
        .await
        .unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    assert!(ws.projects().is_empty());

    let r = ws.add_project("../shared/p.dfproject").await.unwrap();
    assert_eq!(
        ws.project_path(&r),
        root.join("..").join("shared").join("p.dfproject")
    );
}

#[tokio::test]
async fn remove_unregisters_without_touching_the_project_on_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    let bundle = root.join("p.dfproject");
    std::fs::create_dir_all(&bundle).unwrap();
    std::fs::write(bundle.join("data"), b"keep me").unwrap();
    let r = ws.add_project("p.dfproject").await.unwrap();

    assert!(ws.remove_project(&r).await.unwrap());
    assert!(!ws.remove_project(&r).await.unwrap(), "already gone");
    assert!(ws.projects().is_empty());
    assert_eq!(std::fs::read(bundle.join("data")).unwrap(), b"keep me");
    ws.close().await.unwrap();
    assert!(reopen(&root).await.projects().is_empty());
}

#[tokio::test]
async fn a_failed_project_change_leaves_the_handle_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    let keep = ws.add_project("keep.dfproject").await.unwrap();

    // Make publishing the manifest fail: a non-empty directory sits where
    // the file must go.
    std::fs::remove_file(manifest_file(&root)).unwrap();
    std::fs::create_dir_all(manifest_file(&root).join("inside")).unwrap();

    let err = ws.add_project("new.dfproject").await.unwrap_err();
    assert!(matches!(err, CoreError::Storage(_)), "got {err:?}");
    let err = ws.remove_project(&keep).await.unwrap_err();
    assert!(matches!(err, CoreError::Storage(_)), "got {err:?}");
    assert_eq!(
        ws.projects(),
        [keep],
        "in-memory state must not run ahead of disk"
    );
    assert_eq!(
        names_in(&state_dir(&root)),
        vec!["sessions", "workspace.manifest"],
        "failed writes must not leave temp files"
    );
}

// --------------------------------------------- damaged / hostile manifests

#[tokio::test]
async fn a_tampered_manifest_is_caught_by_its_digest_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.add_project("a/p").await.unwrap();
    ws.close().await.unwrap();
    // "a/q" is a perfectly valid project reference, so the manifest is still
    // structurally sound: nothing but the content digest can notice.
    tamper(&manifest_file(&root), "a/p", "a/q");
    let err = WorkspaceService::new().open(&root).await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "got {err:?}");
    assert!(
        matches!(&err, CoreError::Integrity(v) if v.entity.as_deref() == Some("workspace.manifest")),
        "must be the digest check, not a parse failure: {err:?}"
    );
}

#[tokio::test]
async fn a_garbage_manifest_is_a_hard_integrity_error() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    drop(create(&root).await);
    std::fs::write(manifest_file(&root), b"{ not json").unwrap();
    let err = WorkspaceService::new().open(&root).await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "got {err:?}");
}

#[tokio::test]
async fn forged_but_correctly_sealed_manifests_are_refused() {
    let hostile: Vec<(&str, Mutation)> = vec![
        (
            "absolute project path",
            Box::new(|v| v["projects"] = json!(["/etc/passwd"])),
        ),
        (
            "traversal in the middle",
            Box::new(|v| v["projects"] = json!(["a/../../b"])),
        ),
        (
            "duplicate project",
            Box::new(|v| v["projects"] = json!(["a/p", "a/p"])),
        ),
        (
            "unknown field",
            Box::new(|v| v["from_the_future"] = json!(true)),
        ),
        (
            "bad shutdown state",
            Box::new(|v| v["shutdown"] = json!({"state": "exploded"})),
        ),
    ];
    for (name, mutation) in hostile {
        let tmp = tempfile::tempdir().unwrap();
        let root = ws_root(&tmp);
        drop(create(&root).await);
        mutate_manifest(&root, None, mutation).await;
        let err = WorkspaceService::new().open(&root).await.unwrap_err();
        assert!(
            matches!(err, CoreError::Integrity(_)),
            "{name}: got {err:?}"
        );
    }
}

#[tokio::test]
async fn a_manifest_of_another_format_or_a_newer_schema_is_refused_explainably() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    drop(create(&root).await);

    mutate_manifest(&root, None, |v| v["format"] = json!("something-else")).await;
    let err = WorkspaceService::new().open(&root).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");

    mutate_manifest(&root, Some(MANIFEST_SCHEMA_VERSION + 1), |v| {
        v["format"] = json!(WORKSPACE_FORMAT);
    })
    .await;
    let err = WorkspaceService::new().open(&root).await.unwrap_err();
    assert!(matches!(err, CoreError::Compatibility(_)), "got {err:?}");
    assert!(err.to_string().contains("upgrade"), "{err}");
}

// ----------------------------------------------------------- checkpoints

#[tokio::test]
async fn checkpointed_state_survives_a_crash_and_is_restored() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    let s1 = ws.session_id();
    let layout = json!({"sidebar": 280, "panels": ["inspector", "logs"], "ünï": null});
    ws.checkpoint("layout", 3, layout.clone()).await.unwrap();
    ws.checkpoint("tabs", 1, json!(["w1", "w2"])).await.unwrap();
    drop(ws); // crash: never closed

    let ws = reopen(&root).await;
    assert!(matches!(
        ws.previous_session(),
        PreviousSession::Crashed { .. }
    ));
    let restored = ws.section("layout").unwrap();
    assert_eq!(restored.value, layout);
    assert_eq!(restored.schema_version, 3);
    assert_eq!(
        restored.session_id, s1,
        "provenance: which session wrote it"
    );
    assert_ne!(restored.session_id, ws.session_id(), "restored, not new");
    assert_eq!(ws.section("tabs").unwrap().value, json!(["w1", "w2"]));
    assert!(ws.restore_issues().is_empty());
    assert!(ws.section("nope").is_none());
}

#[tokio::test]
async fn a_checkpoint_rewrites_only_its_own_section() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.checkpoint("layout", 1, json!({"a": 1})).await.unwrap();
    ws.checkpoint("tabs", 1, json!(["x"])).await.unwrap();
    let layout_before = std::fs::read(section_file(&root, "layout")).unwrap();

    ws.checkpoint("tabs", 1, json!(["x", "y"])).await.unwrap();

    assert_eq!(
        std::fs::read(section_file(&root, "layout")).unwrap(),
        layout_before,
        "untouched sections must not be rewritten (PRJ-LAW-038)"
    );
    assert_eq!(ws.section("tabs").unwrap().value, json!(["x", "y"]));
}

#[tokio::test]
async fn the_latest_checkpoint_wins_including_its_schema_version() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.checkpoint("layout", 1, json!("old")).await.unwrap();
    ws.checkpoint("layout", 2, json!("new")).await.unwrap();
    ws.close().await.unwrap();

    let ws = reopen(&root).await;
    let s = ws.section("layout").unwrap();
    assert_eq!((s.schema_version, &s.value), (2, &json!("new")));
}

#[tokio::test]
async fn invalid_section_names_are_rejected_and_write_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    for bad in ["", "../escape", "a/b", "a b", ".hidden", "x\0y"] {
        let err = ws.checkpoint(bad, 1, json!(1)).await.unwrap_err();
        assert!(matches!(err, CoreError::Validation(_)), "{bad:?}: {err:?}");
    }
    assert!(names_in(&state_dir(&root).join("sessions")).is_empty());
    assert_eq!(ws.sections().count(), 0);
}

#[tokio::test]
async fn a_failed_checkpoint_leaves_the_in_memory_section_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.checkpoint("layout", 1, json!("good")).await.unwrap();

    // Make publishing fail: a non-empty directory where the file must go.
    let path = section_file(&root, "layout");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir_all(path.join("inside")).unwrap();

    let err = ws.checkpoint("layout", 2, json!("lost")).await.unwrap_err();
    assert!(matches!(err, CoreError::Storage(_)), "got {err:?}");
    let s = ws.section("layout").unwrap();
    assert_eq!((s.schema_version, &s.value), (1, &json!("good")));
    assert_eq!(
        names_in(&state_dir(&root).join("sessions")),
        vec!["layout.json"],
        "a failed checkpoint must not leave temp files behind"
    );
}

#[tokio::test]
async fn sections_come_back_in_name_order() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    for name in ["viewers", "layout", "tabs", "a"] {
        ws.checkpoint(name, 1, json!(name)).await.unwrap();
    }
    let live: Vec<_> = ws.sections().map(|(n, _)| n.to_owned()).collect();
    assert_eq!(live, vec!["a", "layout", "tabs", "viewers"]);
    drop(ws);
    let restored: Vec<_> = reopen(&root)
        .await
        .sections()
        .map(|(n, _)| n.to_owned())
        .collect();
    assert_eq!(restored, live);
}

// ---------------------------------------------- damaged section handling

#[tokio::test]
async fn a_corrupt_section_loses_only_itself_and_heals_on_the_next_checkpoint() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.checkpoint("layout", 1, json!("ORIGINAL")).await.unwrap();
    ws.checkpoint("tabs", 1, json!("fine")).await.unwrap();
    drop(ws);
    tamper(&section_file(&root, "layout"), "ORIGINAL", "TAMPERED");

    let mut ws = reopen(&root).await;
    assert!(
        matches!(
            ws.restore_issues(),
            [RestoreIssue::SectionCorrupt { section, .. }] if section == "layout"
        ),
        "got {:?}",
        ws.restore_issues()
    );
    assert!(
        ws.section("layout").is_none(),
        "damaged state is withheld, not guessed"
    );
    assert_eq!(ws.section("tabs").unwrap().value, json!("fine"));

    ws.checkpoint("layout", 1, json!("rebuilt")).await.unwrap();
    ws.close().await.unwrap();
    let ws = reopen(&root).await;
    assert!(ws.restore_issues().is_empty(), "{:?}", ws.restore_issues());
    assert_eq!(ws.section("layout").unwrap().value, json!("rebuilt"));
}

#[tokio::test]
async fn a_validly_sealed_section_with_the_wrong_shape_is_reported_corrupt() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    drop(create(&root).await);
    sealed::write_file(
        &section_file(&root, "layout"),
        1,
        json!({"not": "a section payload"}),
    )
    .await
    .unwrap();
    let ws = reopen(&root).await;
    assert!(matches!(
        ws.restore_issues(),
        [RestoreIssue::SectionCorrupt { section, .. }] if section == "layout"
    ));
    assert!(ws.section("layout").is_none());
}

#[tokio::test]
async fn files_that_are_not_sections_are_ignored_not_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.checkpoint("layout", 1, json!("real")).await.unwrap();
    drop(ws);

    let dir = state_dir(&root).join("sessions");
    for junk in [
        "notes.txt",
        "layout.tmp-0193a8b4", // interrupted atomic write
        "bad name.json",       // not a valid section name
        "..hidden.json",
        ".json",
    ] {
        std::fs::write(dir.join(junk), b"junk").unwrap();
    }
    std::fs::create_dir_all(dir.join("subdir.json")).unwrap();

    let ws = reopen(&root).await;
    assert!(ws.restore_issues().is_empty(), "{:?}", ws.restore_issues());
    assert_eq!(
        ws.sections().map(|(n, _)| n).collect::<Vec<_>>(),
        vec!["layout"]
    );
}

// ----------------------------------------------------------- misc

#[tokio::test]
async fn debug_output_does_not_leak_interface_state() {
    let tmp = tempfile::tempdir().unwrap();
    let mut ws = create(&ws_root(&tmp)).await;
    ws.checkpoint("layout", 1, json!("SECRET-LAYOUT"))
        .await
        .unwrap();
    let text = format!("{ws:?}");
    assert!(
        text.contains("Workspace") && !text.contains("SECRET-LAYOUT"),
        "{text}"
    );
}

#[tokio::test]
async fn workspaces_are_fully_independent() {
    let tmp = tempfile::tempdir().unwrap();
    let mut a = create(&tmp.path().join("a")).await;
    let b = create(&tmp.path().join("b")).await;
    a.checkpoint("layout", 1, json!("only in a")).await.unwrap();
    a.add_project("p").await.unwrap();

    assert_ne!(a.id(), b.id());
    assert!(b.section("layout").is_none());
    assert!(b.projects().is_empty());
}

// ------------------------------- section problems never block opening

#[tokio::test]
async fn an_unlistable_sessions_directory_is_reported_but_does_not_block_opening() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.add_project("p.dfproject").await.unwrap();
    ws.close().await.unwrap();

    // The sessions "directory" is a file: it cannot be listed.
    let sessions = state_dir(&root).join("sessions");
    std::fs::remove_dir_all(&sessions).unwrap();
    std::fs::write(&sessions, b"not a dir").unwrap();

    let ws = reopen(&root).await;
    assert!(
        matches!(
            ws.restore_issues(),
            [RestoreIssue::SessionStateUnavailable { .. }]
        ),
        "got {:?}",
        ws.restore_issues()
    );
    assert_eq!(ws.sections().count(), 0);
    assert_eq!(ws.projects().len(), 1, "the project list is unaffected");
}

#[cfg(unix)]
#[tokio::test]
async fn an_unreadable_section_is_reported_distinctly_from_a_corrupt_one() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.checkpoint("layout", 1, json!("locked")).await.unwrap();
    ws.checkpoint("tabs", 1, json!("fine")).await.unwrap();
    drop(ws);

    let locked = section_file(&root, "layout");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&locked).is_ok() {
        // Running with privileges that ignore file modes (e.g. root):
        // the condition cannot be produced here.
        return;
    }

    let ws = reopen(&root).await;
    assert!(
        matches!(
            ws.restore_issues(),
            [RestoreIssue::SectionUnreadable { section, .. }] if section == "layout"
        ),
        "got {:?}",
        ws.restore_issues()
    );
    assert_eq!(ws.section("tabs").unwrap().value, json!("fine"));
}

#[cfg(unix)]
#[tokio::test]
async fn symlinks_in_the_sessions_directory_are_never_followed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.checkpoint("real", 1, json!("real")).await.unwrap();
    drop(ws);

    // A perfectly valid section living *outside* the workspace, reachable
    // only through a symlink planted in the sessions directory.
    let outside = tmp.path().join("outside.json");
    std::fs::copy(section_file(&root, "real"), &outside).unwrap();
    std::os::unix::fs::symlink(&outside, section_file(&root, "evil")).unwrap();

    let ws = reopen(&root).await;
    assert_eq!(
        ws.sections().map(|(n, _)| n).collect::<Vec<_>>(),
        vec!["real"]
    );
    assert!(ws.restore_issues().is_empty());
}

#[tokio::test]
async fn a_refused_open_never_rewrites_the_manifest() {
    // Refusing a manifest must not "upgrade", re-seal or otherwise touch a
    // file this build does not understand — it may belong to a newer build.
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    drop(create(&root).await);
    mutate_manifest(&root, Some(MANIFEST_SCHEMA_VERSION + 1), |_| {}).await;
    let newer = std::fs::read(manifest_file(&root)).unwrap();
    WorkspaceService::new().open(&root).await.unwrap_err();
    assert_eq!(std::fs::read(manifest_file(&root)).unwrap(), newer);

    mutate_manifest(&root, Some(MANIFEST_SCHEMA_VERSION), |v| {
        v["format"] = json!("something-else");
    })
    .await;
    let other_format = std::fs::read(manifest_file(&root)).unwrap();
    WorkspaceService::new().open(&root).await.unwrap_err();
    assert_eq!(std::fs::read(manifest_file(&root)).unwrap(), other_format);

    tamper(&manifest_file(&root), "something-else", "something-els3");
    let tampered = std::fs::read(manifest_file(&root)).unwrap();
    WorkspaceService::new().open(&root).await.unwrap_err();
    assert_eq!(std::fs::read(manifest_file(&root)).unwrap(), tampered);
}

#[test]
fn read_failures_map_to_the_issue_the_user_should_see() {
    let name = || "layout".to_owned();

    let corrupt: CoreError = IntegrityViolation::new("digest mismatch").into();
    assert!(matches!(
        issue_for(name(), &corrupt),
        Some(RestoreIssue::SectionCorrupt { section, .. }) if section == "layout"
    ));

    // Not "corrupt": the file may be perfectly intact.
    let denied: CoreError = StorageError::PermissionDenied.into();
    let io: CoreError = StorageError::Io {
        reason: "reading document".into(),
    }
    .into();
    for e in [denied, io] {
        assert!(
            matches!(
                issue_for(name(), &e),
                Some(RestoreIssue::SectionUnreadable { section, .. }) if section == "layout"
            ),
            "{e:?}"
        );
    }

    // Vanished between listing and reading: nothing was lost.
    let gone: CoreError = StorageError::NotFound {
        resource: "layout.json".into(),
    }
    .into();
    assert_eq!(issue_for(name(), &gone), None);
}

// ------------------------------------------------- workspace settings slot

#[tokio::test]
async fn settings_round_trip_across_restarts_and_start_absent() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let ws = create(&root).await;
    assert_eq!(ws.load_settings().await.unwrap(), None, "nothing saved yet");

    ws.save_settings(2, json!({"editor.wrap": true, "ünï": [1, 2]}))
        .await
        .unwrap();
    ws.close().await.unwrap();

    let ws = reopen(&root).await;
    let doc = ws.load_settings().await.unwrap().unwrap();
    assert_eq!(doc.schema_version, 2);
    assert_eq!(doc.value, json!({"editor.wrap": true, "ünï": [1, 2]}));
}

#[tokio::test]
async fn settings_live_outside_the_sessions_directory() {
    // Configuration must survive discarding interface state (PRJ-LAW-018).
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let mut ws = create(&root).await;
    ws.save_settings(1, json!({"k": "v"})).await.unwrap();
    ws.checkpoint("layout", 1, json!("ui")).await.unwrap();
    assert!(state_dir(&root).join("settings.json").is_file());
    assert_eq!(
        names_in(&state_dir(&root).join("sessions")),
        vec!["layout.json"]
    );
    drop(ws);

    std::fs::remove_dir_all(state_dir(&root).join("sessions")).unwrap();
    let ws = reopen(&root).await;
    assert_eq!(
        ws.load_settings().await.unwrap().unwrap().value,
        json!({"k": "v"})
    );
}

#[tokio::test]
async fn a_tampered_settings_document_is_an_integrity_error_not_silently_replaced() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let ws = create(&root).await;
    ws.save_settings(1, json!({"theme": "dark"})).await.unwrap();
    // A structurally valid change: only the digest can notice.
    tamper(&state_dir(&root).join("settings.json"), "dark", "dim!");
    let err = ws.load_settings().await.unwrap_err();
    assert!(
        matches!(&err, CoreError::Integrity(v) if v.entity.as_deref() == Some("settings")),
        "got {err:?}"
    );
    // Loading must not have repaired or touched it.
    assert!(
        std::fs::read_to_string(state_dir(&root).join("settings.json"))
            .unwrap()
            .contains("dim!")
    );
}

#[tokio::test]
async fn a_failed_settings_save_leaves_the_previous_document_intact() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ws_root(&tmp);
    let ws = create(&root).await;
    ws.save_settings(1, json!("old")).await.unwrap();
    let before = std::fs::read(state_dir(&root).join("settings.json")).unwrap();

    // Force the publish to fail: the destination becomes a non-empty directory
    // *after* we set the old bytes aside.
    let path = state_dir(&root).join("settings.json");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir_all(path.join("inside")).unwrap();
    let err = ws.save_settings(2, json!("new")).await.unwrap_err();
    assert!(matches!(err, CoreError::Storage(_)), "got {err:?}");
    assert!(path.join("inside").is_dir(), "destination untouched");
    std::fs::remove_dir_all(&path).unwrap();
    std::fs::write(&path, &before).unwrap();
    assert_eq!(
        ws.load_settings().await.unwrap().unwrap().value,
        json!("old")
    );
    assert_eq!(
        names_in(&state_dir(&root)),
        vec!["sessions", "settings.json", "workspace.manifest"],
        "no temp files left behind"
    );
}
