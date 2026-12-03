#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use dataforge_command_log::CommandLogEntry;
use dataforge_data_model::CommandId;
use serde_json::json;

use super::*;

// ---------------------------------------------------------------- helpers

fn key(kind: &str, id: &str) -> EntityKey {
    EntityKey::new(kind, id).unwrap()
}

fn put(key: &EntityKey, data: serde_json::Value) -> EntityChange {
    EntityChange::Put {
        key: key.clone(),
        schema_version: 1,
        data,
    }
}

fn bundle_dir(tmp: &tempfile::TempDir) -> PathBuf {
    tmp.path().join("p.dfproject")
}

async fn create(dir: &Path) -> Project {
    ProjectService::new()
        .create(dir, PortabilityClass::SelfContained)
        .await
        .unwrap()
}

async fn reopen(dir: &Path) -> Project {
    ProjectService::new().open(dir).await.unwrap()
}

fn file_count(dir: &Path) -> usize {
    std::fs::read_dir(dir).unwrap().count()
}

fn doc_file(bundle: &Path, id: DocumentId) -> PathBuf {
    let needle = id.to_string();
    std::fs::read_dir(bundle.join("documents"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.file_name().unwrap().to_string_lossy().contains(&needle))
        .expect("document file exists")
}

fn manifest_value() -> serde_json::Value {
    serde_json::to_value(Manifest {
        format: PROJECT_FORMAT.to_owned(),
        project_id: ProjectId::new(),
        portability_class: PortabilityClass::SelfContained,
        created_at: UtcTimestamp::now(),
    })
    .unwrap()
}

fn manifest_doc(schema_version: u32, data: serde_json::Value) -> StagedDocument {
    StagedDocument {
        schema_version,
        payload: EntityEnvelope::wrap(&EntityKey::manifest(), data),
    }
}

fn entity_doc(key: &EntityKey, data: serde_json::Value) -> StagedDocument {
    StagedDocument {
        schema_version: 1,
        payload: EntityEnvelope::wrap(key, data),
    }
}

/// A store over a bundle directory that was *not* produced by
/// `ProjectService::create`, for forging states the service would never
/// write itself (hostile or damaged Bundles).
async fn raw_store(dir: &Path) -> LocalDocumentStore {
    std::fs::create_dir_all(dir.join(HISTORY_DIR)).unwrap();
    let log = FileCommandLog::open(dir.join(HISTORY_DIR).join(LOG_FILE))
        .await
        .unwrap();
    LocalDocumentStore::open(dir, Arc::new(log)).await.unwrap()
}

/// Forges a Bundle whose only Snapshot holds exactly `docs`.
async fn forge(dir: &Path, docs: Vec<StagedDocument>) -> Vec<DocumentId> {
    let store = raw_store(dir).await;
    let mut contents = SnapshotContents::new();
    for d in docs {
        contents = contents.with_new_document(d);
    }
    store
        .commit_snapshot(contents, None)
        .await
        .unwrap()
        .new_document_ids
}

struct FlakyLog {
    inner: Arc<FileCommandLog>,
    fail_prepare: AtomicBool,
    fail_commit: AtomicBool,
}

impl FlakyLog {
    async fn over(path: PathBuf) -> Arc<Self> {
        Arc::new(Self {
            inner: Arc::new(FileCommandLog::open(path).await.unwrap()),
            fail_prepare: AtomicBool::new(false),
            fail_commit: AtomicBool::new(false),
        })
    }

    fn injected() -> CoreError {
        StorageError::Io {
            reason: "injected test fault".to_owned(),
        }
        .into()
    }
}

#[async_trait::async_trait]
impl CommandLog for FlakyLog {
    async fn append_prepared(
        &self,
        intent: serde_json::Value,
        expected_parent: Option<SnapshotId>,
    ) -> Result<(CommandId, u64), CoreError> {
        if self.fail_prepare.load(Ordering::SeqCst) {
            return Err(Self::injected());
        }
        self.inner.append_prepared(intent, expected_parent).await
    }

    async fn mark_committed(&self, command_id: CommandId) -> Result<(), CoreError> {
        if self.fail_commit.load(Ordering::SeqCst) {
            return Err(Self::injected());
        }
        self.inner.mark_committed(command_id).await
    }

    async fn read_committed(&self) -> Result<Vec<CommandLogEntry>, CoreError> {
        self.inner.read_committed().await
    }
}

// ------------------------------------------------------ create / open

#[tokio::test]
async fn create_then_open_round_trips_identity_and_class() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let created = ProjectService::new()
        .create(&dir, PortabilityClass::Reference)
        .await
        .unwrap();
    let (id, head, at) = (created.id(), created.head(), created.created_at());
    drop(created);

    let opened = reopen(&dir).await;
    assert_eq!(opened.id(), id);
    assert_eq!(opened.portability_class(), PortabilityClass::Reference);
    assert_eq!(opened.head(), head);
    assert_eq!(opened.created_at(), at);
    assert!(!opened.is_read_only());
    assert!(opened.integrity().is_clean());
    assert_eq!(opened.entities().count(), 0);
}

#[tokio::test]
async fn a_fresh_project_has_one_snapshot_holding_only_the_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let project = create(&dir).await;

    let history = project.history().await.unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, project.head());
    assert_eq!(history[0].parent, None);
    assert_eq!(history[0].document_count, 1);

    // Layout matches docs/12 §3.2: Core directories plus the Command Log.
    assert!(dir.join("documents").is_dir());
    assert!(dir.join("snapshots").is_dir());
    assert!(dir.join("history").join("command.log").is_file());
}

#[tokio::test]
async fn each_project_gets_its_own_identity() {
    let tmp = tempfile::tempdir().unwrap();
    let a = create(&tmp.path().join("a")).await;
    let b = create(&tmp.path().join("b")).await;
    assert_ne!(a.id(), b.id());
}

#[tokio::test]
async fn create_refuses_a_non_empty_directory_and_touches_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("keep.txt"), b"precious").unwrap();

    let err = ProjectService::new()
        .create(&dir, PortabilityClass::SelfContained)
        .await
        .unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    assert_eq!(file_count(&dir), 1, "create must not add anything");
    assert_eq!(std::fs::read(dir.join("keep.txt")).unwrap(), b"precious");
}

#[tokio::test]
async fn create_accepts_an_existing_empty_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    std::fs::create_dir_all(&dir).unwrap();
    let project = create(&dir).await;
    assert!(!project.is_read_only());
}

#[tokio::test]
async fn create_refuses_a_path_that_is_a_file() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("not-a-dir");
    std::fs::write(&path, b"x").unwrap();
    let err = ProjectService::new()
        .create(&path, PortabilityClass::SelfContained)
        .await
        .unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    assert_eq!(std::fs::read(&path).unwrap(), b"x");
}

#[tokio::test]
async fn create_never_clobbers_an_existing_project() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let original = create(&dir).await;
    let id = original.id();
    drop(original);

    let err = ProjectService::new()
        .create(&dir, PortabilityClass::Redacted)
        .await
        .unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    assert_eq!(reopen(&dir).await.id(), id, "original must be untouched");
}

#[tokio::test]
async fn open_rejects_what_is_not_a_bundle_without_turning_it_into_one() {
    let tmp = tempfile::tempdir().unwrap();

    // An empty directory: must not be silently initialised as a Bundle.
    let empty = tmp.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let err = ProjectService::new().open(&empty).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    assert_eq!(file_count(&empty), 0, "open must not create files");

    // A missing path.
    let err = ProjectService::new()
        .open(tmp.path().join("nope"))
        .await
        .unwrap_err();
    assert!(
        matches!(err, CoreError::Storage(StorageError::NotFound { .. })),
        "got {err:?}"
    );

    // A file.
    let file = tmp.path().join("file");
    std::fs::write(&file, b"x").unwrap();
    let err = ProjectService::new().open(&file).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
}

#[tokio::test]
async fn errors_never_contain_filesystem_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let secret_dir = tmp.path().join("very-secret-user-dir");
    let missing = ProjectService::new().open(&secret_dir).await.unwrap_err();
    std::fs::create_dir_all(&secret_dir).unwrap();
    let not_bundle = ProjectService::new().open(&secret_dir).await.unwrap_err();
    for err in [missing, not_bundle] {
        let text = format!("{err} / {err:?}");
        assert!(
            !text.contains("very-secret-user-dir"),
            "path leaked: {text}"
        );
    }
}

// ------------------------------------------------------------- save

#[tokio::test]
async fn save_commits_every_change_as_one_snapshot() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let mut project = create(&dir).await;
    let before = project.head();

    let wf = key("workflow", "w1");
    let note = key("annotation", "n1");
    let art = key("artifact", "a1");
    let rich = json!({"name": "Décodeur ✓", "nodes": [1, 2, {"k": null}], "ok": true});
    let saved = project
        .save(vec![
            put(&wf, rich.clone()),
            put(&note, json!("hello")),
            put(&art, json!(3.5)),
        ])
        .await
        .unwrap();

    assert_eq!(saved, Some(project.head()));
    assert_ne!(project.head(), before);
    let history = project.history().await.unwrap();
    assert_eq!(history.len(), 2, "three changes, ONE new snapshot");
    assert_eq!(history[0].parent, Some(before));
    assert_eq!(history[0].document_count, 4, "manifest + 3 entities");

    let keys: Vec<_> = project.entities().cloned().collect();
    // Deterministic order: lexicographic by (kind, id) — "annotation" < "artifact" < "workflow".
    assert_eq!(
        keys,
        vec![note.clone(), art.clone(), wf.clone()],
        "key order"
    );
    let record = project.read_entity(&wf).await.unwrap();
    assert_eq!(record.key, wf);
    assert_eq!(record.schema_version, 1);
    assert_eq!(record.data, rich);
}

#[tokio::test]
async fn saved_state_survives_a_restart() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let wf = key("workflow", "w1");
    let head = {
        let mut project = create(&dir).await;
        project.save(vec![put(&wf, json!({"v": 1}))]).await.unwrap();
        project.head()
    };

    let reopened = reopen(&dir).await;
    assert_eq!(reopened.head(), head);
    assert_eq!(
        reopened.entities().cloned().collect::<Vec<_>>(),
        vec![wf.clone()]
    );
    assert_eq!(
        reopened.read_entity(&wf).await.unwrap().data,
        json!({"v": 1})
    );
}

#[tokio::test]
async fn replacing_one_entity_re_commits_only_that_one() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let mut project = create(&dir).await;
    let (a, b) = (key("workflow", "a"), key("workflow", "b"));
    project
        .save(vec![put(&a, json!(1)), put(&b, json!(2))])
        .await
        .unwrap();
    let (a_before, b_before) = (
        project.document_id_of(&a).unwrap(),
        project.document_id_of(&b).unwrap(),
    );
    let documents_before = file_count(&dir.join("documents"));

    project
        .save(vec![EntityChange::Put {
            key: a.clone(),
            schema_version: 7,
            data: json!(99),
        }])
        .await
        .unwrap();

    assert_ne!(
        project.document_id_of(&a).unwrap(),
        a_before,
        "a was replaced"
    );
    assert_eq!(
        project.document_id_of(&b).unwrap(),
        b_before,
        "b was carried over"
    );
    assert_eq!(
        file_count(&dir.join("documents")),
        documents_before + 1,
        "exactly one new Document written"
    );
    let a_now = project.read_entity(&a).await.unwrap();
    assert_eq!((a_now.schema_version, a_now.data), (7, json!(99)));
    assert_eq!(project.read_entity(&b).await.unwrap().data, json!(2));
}

#[tokio::test]
async fn removing_an_entity_drops_it_from_the_project() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let mut project = create(&dir).await;
    let (a, b) = (key("workflow", "a"), key("workflow", "b"));
    project
        .save(vec![put(&a, json!(1)), put(&b, json!(2))])
        .await
        .unwrap();

    project
        .save(vec![EntityChange::Remove(a.clone())])
        .await
        .unwrap();

    assert_eq!(
        project.entities().cloned().collect::<Vec<_>>(),
        vec![b.clone()]
    );
    let err = project.read_entity(&a).await.unwrap_err();
    assert!(
        matches!(err, CoreError::Storage(StorageError::NotFound { .. })),
        "got {err:?}"
    );
    let reopened = reopen(&dir).await;
    assert_eq!(reopened.entities().cloned().collect::<Vec<_>>(), vec![b]);
    // History is never rewritten: the removal is a new snapshot.
    assert_eq!(reopened.history().await.unwrap().len(), 3);
}

#[tokio::test]
async fn an_empty_save_is_a_no_op() {
    let tmp = tempfile::tempdir().unwrap();
    let mut project = create(&bundle_dir(&tmp)).await;
    let head = project.head();
    assert_eq!(project.save(Vec::new()).await.unwrap(), None);
    assert_eq!(project.head(), head);
    assert_eq!(project.history().await.unwrap().len(), 1);
}

#[tokio::test]
async fn rejected_batches_leave_no_trace_and_apply_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let mut project = create(&dir).await;
    let a = key("workflow", "a");
    project.save(vec![put(&a, json!(1))]).await.unwrap();

    let head = project.head();
    let (docs, snaps) = (
        file_count(&dir.join("documents")),
        file_count(&dir.join("snapshots")),
    );
    let ghost = key("workflow", "ghost");
    let fresh = key("workflow", "fresh");
    let manifest = EntityKey::manifest();

    let bad_batches: Vec<Vec<EntityChange>> = vec![
        // Same entity twice (Put+Put, Put+Remove).
        vec![put(&a, json!(1)), put(&a, json!(2))],
        vec![put(&a, json!(1)), EntityChange::Remove(a.clone())],
        // Removing something that does not exist.
        vec![EntityChange::Remove(ghost)],
        // The reserved manifest is untouchable.
        vec![put(&manifest, json!({}))],
        vec![EntityChange::Remove(manifest)],
        // A valid change must NOT slip through alongside an invalid one.
        vec![
            put(&fresh, json!(1)),
            EntityChange::Remove(key("workflow", "nope")),
        ],
    ];
    for batch in bad_batches {
        let err = project.save(batch).await.unwrap_err();
        assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    }

    assert_eq!(project.head(), head);
    assert_eq!(
        file_count(&dir.join("documents")),
        docs,
        "no orphan Documents"
    );
    assert_eq!(
        file_count(&dir.join("snapshots")),
        snaps,
        "no orphan Snapshots"
    );
    assert_eq!(project.entities().cloned().collect::<Vec<_>>(), vec![a]);
}

#[tokio::test]
async fn reading_an_unknown_entity_is_not_found() {
    let tmp = tempfile::tempdir().unwrap();
    let project = create(&bundle_dir(&tmp)).await;
    let err = project
        .read_entity(&key("workflow", "nope"))
        .await
        .unwrap_err();
    assert!(
        matches!(err, CoreError::Storage(StorageError::NotFound { .. })),
        "got {err:?}"
    );
}

#[tokio::test]
async fn history_is_newest_first_with_a_consistent_parent_chain() {
    let tmp = tempfile::tempdir().unwrap();
    let mut project = create(&bundle_dir(&tmp)).await;
    let first = project.head();
    for i in 0..3 {
        project
            .save(vec![put(&key("workflow", &format!("w{i}")), json!(i))])
            .await
            .unwrap();
    }
    let history = project.history().await.unwrap();
    assert_eq!(history.len(), 4);
    assert_eq!(history[0].id, project.head());
    for pair in history.windows(2) {
        assert_eq!(pair[0].parent, Some(pair[1].id));
    }
    assert_eq!(history[3].id, first);
    assert_eq!(history[3].parent, None);
    assert_eq!(
        history.iter().map(|h| h.document_count).collect::<Vec<_>>(),
        vec![4, 3, 2, 1]
    );
}

#[tokio::test]
async fn debug_output_does_not_leak_entity_content() {
    let tmp = tempfile::tempdir().unwrap();
    let mut project = create(&bundle_dir(&tmp)).await;
    project
        .save(vec![put(&key("workflow", "w"), json!("SECRET-PAYLOAD"))])
        .await
        .unwrap();
    let text = format!("{project:?}");
    assert!(
        text.contains("Project") && !text.contains("SECRET-PAYLOAD"),
        "{text}"
    );
}

// ------------------------------------------- integrity: read-only opens

#[tokio::test]
async fn a_corrupt_entity_document_opens_read_only_and_fails_closed() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let (a, b) = (key("workflow", "a"), key("workflow", "b"));
    let a_doc = {
        let mut p = create(&dir).await;
        p.save(vec![put(&a, json!("ORIGINAL")), put(&b, json!("fine"))])
            .await
            .unwrap();
        p.document_id_of(&a).unwrap()
    };
    let file = doc_file(&dir, a_doc);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("ORIGINAL", "TAMPERED")).unwrap();

    let mut p = reopen(&dir).await;
    assert!(p.is_read_only());
    assert!(
        matches!(
            p.integrity().issues.as_slice(),
            [IntegrityIssue::DocumentCorrupt { document_id, .. }] if *document_id == a_doc
        ),
        "got {:?}",
        p.integrity()
    );
    // Healthy data stays readable; the broken entity is withheld, not guessed.
    assert_eq!(p.read_entity(&b).await.unwrap().data, json!("fine"));
    assert!(p.entities().all(|k| *k != a));
    // And nothing may be written on top of a Project in doubt.
    let err = p.save(vec![put(&b, json!("new"))]).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
    assert!(err.to_string().contains("read-only"), "{err}");
}

#[tokio::test]
async fn a_missing_entity_document_is_reported_not_hidden() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let a = key("workflow", "a");
    let a_doc = {
        let mut p = create(&dir).await;
        p.save(vec![put(&a, json!(1))]).await.unwrap();
        p.document_id_of(&a).unwrap()
    };
    std::fs::remove_file(doc_file(&dir, a_doc)).unwrap();

    let p = reopen(&dir).await;
    assert!(p.is_read_only());
    assert_eq!(
        p.integrity().issues,
        vec![IntegrityIssue::DocumentMissing { document_id: a_doc }]
    );
}

#[tokio::test]
async fn corruption_that_appears_after_open_is_still_caught_at_read_time() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let a = key("workflow", "a");
    let mut p = create(&dir).await;
    p.save(vec![put(&a, json!("ORIGINAL"))]).await.unwrap();
    let file = doc_file(&dir, p.document_id_of(&a).unwrap());
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("ORIGINAL", "TAMPERED")).unwrap();

    // The handle is still "clean" (it verified at open), but a read
    // re-verifies the digest and refuses rather than returning bad data.
    let err = p.read_entity(&a).await.unwrap_err();
    assert!(
        matches!(
            err,
            CoreError::Integrity(_) | CoreError::Storage(StorageError::Corrupt { .. })
        ),
        "got {err:?}"
    );
}

#[tokio::test]
async fn documents_swapped_after_open_are_caught_by_the_identity_check() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let (a, b) = (key("workflow", "a"), key("workflow", "b"));
    let mut p = create(&dir).await;
    p.save(vec![put(&a, json!("AAA")), put(&b, json!("BBB"))])
        .await
        .unwrap();
    let (fa, fb) = (
        doc_file(&dir, p.document_id_of(&a).unwrap()),
        doc_file(&dir, p.document_id_of(&b).unwrap()),
    );
    let (ta, tb) = (std::fs::read(&fa).unwrap(), std::fs::read(&fb).unwrap());
    std::fs::write(&fa, tb).unwrap();
    std::fs::write(&fb, ta).unwrap();

    // Each file is internally valid (its digest matches its own content),
    // so the Core digest check passes — only the entity-identity check can
    // notice that the Document under a's id now holds b.
    let err = p.read_entity(&a).await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "got {err:?}");
    assert!(err.to_string().contains("expected workflow/a"), "{err}");
}

#[tokio::test]
async fn a_document_that_is_not_an_entity_envelope_is_malformed() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let ids = forge(
        &dir,
        vec![
            manifest_doc(MANIFEST_SCHEMA_VERSION, manifest_value()),
            StagedDocument {
                schema_version: 1,
                payload: json!({"i_am": "not an envelope"}),
            },
        ],
    )
    .await;

    let p = reopen(&dir).await;
    assert!(p.is_read_only());
    assert!(
        matches!(
            p.integrity().issues.as_slice(),
            [IntegrityIssue::DocumentMalformed { document_id, .. }] if *document_id == ids[1]
        ),
        "got {:?}",
        p.integrity()
    );
}

#[tokio::test]
async fn two_documents_claiming_one_entity_are_ambiguous_and_withheld() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let w1 = key("workflow", "w1");
    let ids = forge(
        &dir,
        vec![
            manifest_doc(MANIFEST_SCHEMA_VERSION, manifest_value()),
            entity_doc(&w1, json!("first claim")),
            entity_doc(&w1, json!("second claim")),
            entity_doc(&key("workflow", "w2"), json!("unambiguous")),
        ],
    )
    .await;

    let p = reopen(&dir).await;
    assert!(p.is_read_only());
    assert_eq!(
        p.integrity().issues,
        vec![IntegrityIssue::DuplicateEntity {
            key: w1.clone(),
            document_ids: vec![ids[1], ids[2]],
        }]
    );
    let listed: Vec<_> = p.entities().cloned().collect();
    assert_eq!(
        listed,
        vec![key("workflow", "w2")],
        "ambiguous entity withheld"
    );
}

#[tokio::test]
async fn a_reserved_kind_with_the_wrong_id_is_malformed_not_a_second_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let impostor = key(MANIFEST_KIND, "impostor");
    forge(
        &dir,
        vec![
            manifest_doc(MANIFEST_SCHEMA_VERSION, manifest_value()),
            entity_doc(&impostor, json!({})),
        ],
    )
    .await;
    let p = reopen(&dir).await;
    assert!(p.is_read_only());
    assert!(matches!(
        p.integrity().issues.as_slice(),
        [IntegrityIssue::DocumentMalformed { .. }]
    ));
}

// ------------------------------------------- integrity: hard errors

#[tokio::test]
async fn a_snapshot_without_a_manifest_cannot_be_opened() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    forge(&dir, vec![entity_doc(&key("workflow", "w"), json!(1))]).await;
    let err = ProjectService::new().open(&dir).await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "got {err:?}");
}

#[tokio::test]
async fn an_unreadable_manifest_is_a_hard_error_not_a_read_only_open() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let ids = forge(
        &dir,
        vec![
            manifest_doc(MANIFEST_SCHEMA_VERSION, manifest_value()),
            entity_doc(&key("workflow", "w"), json!(1)),
        ],
    )
    .await;
    std::fs::remove_file(doc_file(&dir, ids[0])).unwrap();
    let err = ProjectService::new().open(&dir).await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "got {err:?}");
    assert!(err.to_string().contains("no project manifest"), "{err}");
}

#[tokio::test]
async fn two_manifests_make_the_identity_ambiguous() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    forge(
        &dir,
        vec![
            manifest_doc(MANIFEST_SCHEMA_VERSION, manifest_value()),
            manifest_doc(MANIFEST_SCHEMA_VERSION, manifest_value()),
        ],
    )
    .await;
    let err = ProjectService::new().open(&dir).await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "got {err:?}");
}

#[tokio::test]
async fn a_manifest_from_a_newer_build_is_refused_with_an_explanation() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    forge(
        &dir,
        vec![manifest_doc(MANIFEST_SCHEMA_VERSION + 1, manifest_value())],
    )
    .await;
    let err = ProjectService::new().open(&dir).await.unwrap_err();
    assert!(matches!(err, CoreError::Compatibility(_)), "got {err:?}");
    assert!(err.to_string().contains("upgrade"), "{err}");
}

#[tokio::test]
async fn a_manifest_of_another_format_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let mut data = manifest_value();
    data["format"] = json!("something-else");
    forge(&dir, vec![manifest_doc(MANIFEST_SCHEMA_VERSION, data)]).await;
    let err = ProjectService::new().open(&dir).await.unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)), "got {err:?}");
}

#[tokio::test]
async fn a_manifest_with_unknown_fields_is_refused_not_silently_trimmed() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    let mut data = manifest_value();
    data["from_the_future"] = json!(1);
    forge(&dir, vec![manifest_doc(MANIFEST_SCHEMA_VERSION, data)]).await;
    let err = ProjectService::new().open(&dir).await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "got {err:?}");
}

#[tokio::test]
async fn a_corrupt_head_snapshot_record_is_a_hard_error() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = bundle_dir(&tmp);
    drop(create(&dir).await);
    let snapshot_file = std::fs::read_dir(dir.join("snapshots"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::write(snapshot_file, b"{ not json").unwrap();
    let err = ProjectService::new().open(&dir).await.unwrap_err();
    assert!(matches!(err, CoreError::Integrity(_)), "got {err:?}");
}

// ----------------------------------------------- fault injection

#[tokio::test]
async fn a_failed_save_leaves_the_handle_untouched_and_can_be_retried() {
    for fail_at_prepare in [true, false] {
        let tmp = tempfile::tempdir().unwrap();
        let dir = bundle_dir(&tmp);
        drop(create(&dir).await);

        let flaky = FlakyLog::over(dir.join(HISTORY_DIR).join(LOG_FILE)).await;
        let mut p = Project::open_inner(&dir, Some(flaky.clone()))
            .await
            .unwrap();
        let head = p.head();
        let a = key("workflow", "a");

        let flag = if fail_at_prepare {
            &flaky.fail_prepare
        } else {
            &flaky.fail_commit
        };
        flag.store(true, Ordering::SeqCst);
        let err = p.save(vec![put(&a, json!(1))]).await.unwrap_err();
        assert!(matches!(err, CoreError::Storage(_)), "got {err:?}");
        assert_eq!(
            p.head(),
            head,
            "HEAD must not advance (prepare={fail_at_prepare})"
        );
        assert_eq!(p.entities().count(), 0, "index must not change");
        assert!(!p.is_read_only());

        // Retry succeeds once the fault clears.
        flag.store(false, Ordering::SeqCst);
        assert!(p.save(vec![put(&a, json!(1))]).await.unwrap().is_some());
        drop(p);

        // After a restart only the successful save exists: the failed
        // attempt's orphan files are invisible.
        let reopened = reopen(&dir).await;
        assert_eq!(
            reopened.entities().cloned().collect::<Vec<_>>(),
            vec![a.clone()]
        );
        assert_eq!(reopened.history().await.unwrap().len(), 2);
        assert!(!reopened.is_read_only());
        assert_eq!(reopened.read_entity(&a).await.unwrap().data, json!(1));
    }
}

#[tokio::test]
async fn a_failed_create_cleans_up_so_a_retry_is_not_blocked() {
    for pre_existing in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let dir = bundle_dir(&tmp);
        if pre_existing {
            std::fs::create_dir_all(&dir).unwrap();
        }
        let flaky = FlakyLog::over(tmp.path().join("elsewhere.log")).await;
        flaky.fail_commit.store(true, Ordering::SeqCst);

        let err = Project::create_inner(&dir, PortabilityClass::SelfContained, Some(flaky))
            .await
            .unwrap_err();
        assert!(matches!(err, CoreError::Storage(_)), "got {err:?}");
        if pre_existing {
            assert!(dir.is_dir(), "a directory the caller supplied is kept");
            assert_eq!(file_count(&dir), 0, "but emptied of what create made");
        } else {
            assert!(!dir.exists(), "a directory create made is removed");
        }

        // The retry works in the same place.
        let project = create(&dir).await;
        assert!(project.history().await.unwrap().len() == 1);
    }
}
