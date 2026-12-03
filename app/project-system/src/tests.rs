#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::Ordering;

use dataforge_project_service::{EntityChange, EntityKey, IntegrityIssue};
use serde_json::json;

use super::*;

// ---------------------------------------------------------------- helpers

const CLASS: PortabilityClass = PortabilityClass::SelfContained;

fn live(ps: &ProjectSystem) -> usize {
    ps.inner.counters.live.load(Ordering::SeqCst)
}

fn high_water(ps: &ProjectSystem) -> usize {
    ps.inner.counters.high_water.load(Ordering::SeqCst)
}

async fn create(ps: &ProjectSystem, dir: &Path) -> ProjectHandle {
    ps.create(dir, CLASS).await.unwrap()
}

// ----------------------------------------------------- single-handle rule

#[tokio::test]
async fn every_open_of_one_bundle_returns_the_same_handle() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let a = create(&ps, &dir).await;
    let b = ps.open(&dir).await.unwrap();
    let c = ps.open(&dir).await.unwrap();
    assert!(a.same_as(&b) && b.same_as(&c));
    assert_eq!(ps.open_count().await, 1);
    assert_eq!(live(&ps), 1, "one Project in memory, not three");
}

#[tokio::test]
async fn a_created_project_is_registered_as_open() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    assert!(ps.is_open(tmp.path()).await.is_ok());
    let handle = create(&ps, &dir).await;
    assert!(ps.is_open(&dir).await.unwrap());
    let id = handle.read().await.id();
    assert_eq!(ps.open(&dir).await.unwrap().read().await.id(), id);
}

#[tokio::test]
async fn different_bundles_get_independent_projects() {
    let tmp = tempfile::tempdir().unwrap();
    let ps = ProjectSystem::new();
    let a = create(&ps, &tmp.path().join("a")).await;
    let b = create(&ps, &tmp.path().join("b")).await;
    assert!(!a.same_as(&b));
    assert_ne!(a.read().await.id(), b.read().await.id());
    assert_eq!(ps.open_count().await, 2);
    assert_eq!(live(&ps), 2);
}

#[tokio::test]
async fn different_spellings_of_one_path_share_a_project() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    std::fs::create_dir_all(tmp.path().join("elsewhere")).unwrap();
    let ps = ProjectSystem::new();
    let a = create(&ps, &dir).await;

    let roundabout = tmp.path().join("elsewhere").join("..").join("p.dfproject");
    let b = ps.open(&roundabout).await.unwrap();
    assert!(a.same_as(&b));
    assert_eq!(live(&ps), 1);
}

#[cfg(unix)]
#[tokio::test]
async fn a_symlink_to_a_bundle_resolves_to_the_same_project() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("real.dfproject");
    let alias = tmp.path().join("alias.dfproject");
    let ps = ProjectSystem::new();
    let a = create(&ps, &dir).await;
    std::os::unix::fs::symlink(&dir, &alias).unwrap();

    let b = ps.open(&alias).await.unwrap();
    assert!(a.same_as(&b), "an alias must not yield a second handle");
    assert_eq!(live(&ps), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_opens_of_a_closed_bundle_build_exactly_one_project() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let first = create(&ps, &dir).await;
    assert_eq!(ps.release(first).await, Release::Closed);
    assert_eq!(live(&ps), 0);

    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..16 {
        let (ps, dir) = (ps.clone(), dir.clone());
        tasks.spawn(async move { ps.open(&dir).await.unwrap() });
    }
    let mut handles = Vec::new();
    while let Some(r) = tasks.join_next().await {
        handles.push(r.unwrap());
    }

    assert_eq!(handles.len(), 16);
    assert!(handles.windows(2).all(|w| w[0].same_as(&w[1])));
    assert_eq!(high_water(&ps), 1, "two live Projects must never coexist");
    assert_eq!(live(&ps), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_open_and_release_never_yield_two_live_projects() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let first = create(&ps, &dir).await;
    ps.release(first).await;

    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..8 {
        let (ps, dir) = (ps.clone(), dir.clone());
        tasks.spawn(async move {
            for _ in 0..40 {
                let handle = ps.open(&dir).await.unwrap();
                tokio::task::yield_now().await;
                ps.release(handle).await;
            }
        });
    }
    while let Some(r) = tasks.join_next().await {
        r.unwrap();
    }

    assert_eq!(
        high_water(&ps),
        1,
        "the single-handle invariant was violated"
    );
    assert_eq!(live(&ps), 0, "everything released: nothing may linger");
    assert_eq!(ps.open_count().await, 0);
}

/// The two properties below are race *windows*: random stress cannot reliably
/// land in them (mutation testing proved it — both mutants survived), so each
/// is pinned by a deterministic construction instead.
#[tokio::test]
async fn release_does_not_close_a_project_while_an_open_is_mid_flight() {
    let tmp = tempfile::tempdir().unwrap();
    let ps = ProjectSystem::new();
    let a = create(&ps, &tmp.path().join("p")).await;

    // An `open` that has fetched the registry cell but not yet cloned the
    // handle out of it holds exactly this: a clone of the cell.
    let in_flight = {
        let registry = ps.inner.registry.lock().await;
        Arc::clone(registry.values().next().unwrap())
    };
    assert_eq!(ps.release(a).await, Release::StillOpen { holders: 1 });
    assert_eq!(live(&ps), 1, "closed under the opener's feet");

    // The opener now completes and receives its handle.
    let handle = in_flight.get().cloned().unwrap();
    drop(in_flight);
    assert_eq!(ps.release(handle).await, Release::Closed);
    assert_eq!(live(&ps), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn teardown_finishes_before_a_replacement_project_can_be_built() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let handle = create(&ps, &dir).await;

    // Make closing a Project slow, then try to reopen it mid-teardown.
    ps.inner.counters.drop_delay_ms.store(60, Ordering::SeqCst);
    let releaser = {
        let ps = ps.clone();
        tokio::spawn(async move { ps.release(handle).await })
    };
    tokio::time::sleep(std::time::Duration::from_millis(15)).await; // release now holds the lock
    let opener = {
        let (ps, dir) = (ps.clone(), dir.clone());
        tokio::spawn(async move { ps.open(&dir).await.unwrap() })
    };

    assert_eq!(releaser.await.unwrap(), Release::Closed);
    let reopened = opener.await.unwrap();
    assert_eq!(
        high_water(&ps),
        1,
        "the old Project was still alive when its replacement was built"
    );
    ps.inner.counters.drop_delay_ms.store(0, Ordering::SeqCst);
    drop(reopened);
}

// --------------------------------------------------------- failure paths

#[tokio::test]
async fn a_failed_open_registers_nothing_and_does_not_block_a_retry() {
    let tmp = tempfile::tempdir().unwrap();
    let empty = tmp.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let ps = ProjectSystem::new();

    let err = ps.open(&empty).await.unwrap_err();
    assert!(
        matches!(err, ProjectSystemError::Project(CoreError::Validation(_))),
        "got {err:?}"
    );
    assert_eq!(ps.open_count().await, 0);
    assert!(
        ps.inner.registry.lock().await.is_empty(),
        "no leftover registry entry"
    );

    let err = ps.open(tmp.path().join("nope")).await.unwrap_err();
    assert!(
        matches!(
            err,
            ProjectSystemError::PathUnresolvable(std::io::ErrorKind::NotFound)
        ),
        "got {err:?}"
    );

    // The same location is usable afterwards.
    let handle = create(&ps, &empty).await;
    assert!(ps.is_open(&empty).await.unwrap());
    drop(handle);
}

#[tokio::test]
async fn errors_do_not_leak_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let ps = ProjectSystem::new();
    let secret = tmp.path().join("very-secret-user-dir");
    let missing = ps.open(&secret).await.unwrap_err();
    std::fs::create_dir_all(&secret).unwrap();
    let not_bundle = ps.open(&secret).await.unwrap_err();
    for err in [missing, not_bundle] {
        let text = format!("{err} / {err:?}");
        assert!(
            !text.contains("very-secret-user-dir"),
            "path leaked: {text}"
        );
    }
}

#[tokio::test]
async fn creating_over_a_stale_registration_is_refused_and_recoverable() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let old = create(&ps, &dir).await;

    // The folder is deleted behind the application's back, then recreated.
    std::fs::remove_dir_all(&dir).unwrap();
    let err = ps.create(&dir, CLASS).await.unwrap_err();
    assert!(
        matches!(err, ProjectSystemError::AlreadyRegistered),
        "got {err:?}"
    );
    assert!(
        dir.join("history").is_dir(),
        "the new bundle exists on disk"
    );

    // Releasing needs no path, so the stale handle can always be given back.
    assert_eq!(ps.release(old).await, Release::Closed);
    let fresh = ps.open(&dir).await.unwrap();
    assert!(!fresh.read().await.is_read_only());
}

// -------------------------------------------------------------- release

#[tokio::test]
async fn releasing_the_last_holder_closes_the_project_and_reopening_is_fresh() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let handle = create(&ps, &dir).await;
    let id = handle.read().await.id();

    assert_eq!(ps.release(handle).await, Release::Closed);
    assert_eq!(ps.open_count().await, 0);
    assert_eq!(
        live(&ps),
        0,
        "the Project itself must be gone, not just unregistered"
    );
    assert!(!ps.is_open(&dir).await.unwrap());

    let again = ps.open(&dir).await.unwrap();
    assert_eq!(
        again.read().await.id(),
        id,
        "same Bundle, reloaded from disk"
    );
    assert_eq!(live(&ps), 1);
}

#[tokio::test]
async fn a_project_stays_open_until_its_last_holder_releases_it() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let a = create(&ps, &dir).await;
    let b = ps.open(&dir).await.unwrap();
    let c = b.clone();

    assert_eq!(ps.release(a).await, Release::StillOpen { holders: 2 });
    assert_eq!(ps.release(b).await, Release::StillOpen { holders: 1 });
    assert!(
        c.read().await.integrity().is_clean(),
        "still usable by the last holder"
    );
    assert_eq!(ps.open_count().await, 1);

    assert_eq!(ps.release(c).await, Release::Closed);
    assert_eq!(ps.open_count().await, 0);
}

#[tokio::test]
async fn releasing_a_foreign_handle_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let (ours, theirs) = (ProjectSystem::new(), ProjectSystem::new());
    let mine = create(&ours, &tmp.path().join("a")).await;
    let alien = create(&theirs, &tmp.path().join("b")).await;

    assert_eq!(ours.release(alien).await, Release::NotRegistered);
    assert_eq!(ours.open_count().await, 1);
    assert_eq!(
        theirs.open_count().await,
        1,
        "the other system is unaffected"
    );
    assert!(mine.read().await.integrity().is_clean());
}

// --------------------------------------------------------- using handles

#[tokio::test]
async fn handles_support_concurrent_reads_and_exclusive_writes() {
    let tmp = tempfile::tempdir().unwrap();
    let ps = ProjectSystem::new();
    let handle = create(&ps, &tmp.path().join("p")).await;
    let key = EntityKey::new("workflow", "w1").unwrap();

    handle
        .write()
        .await
        .save(vec![EntityChange::Put {
            key: key.clone(),
            schema_version: 1,
            data: json!({"nodes": 3}),
        }])
        .await
        .unwrap();

    // Two simultaneous readers must not block each other.
    let (r1, r2) = (handle.read().await, handle.read().await);
    assert_eq!(
        r1.read_entity(&key).await.unwrap().data,
        json!({"nodes": 3})
    );
    assert_eq!(r2.entities().count(), 1);
}

#[tokio::test]
async fn a_damaged_project_opens_read_only_through_the_system() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let handle = create(&ps, &dir).await;
    let key = EntityKey::new("workflow", "w1").unwrap();
    handle
        .write()
        .await
        .save(vec![EntityChange::Put {
            key: key.clone(),
            schema_version: 1,
            data: json!("ORIGINAL"),
        }])
        .await
        .unwrap();
    ps.release(handle).await;

    // Damage the entity's Document (a structurally valid change: only the
    // digest can notice).
    let doc = std::fs::read_dir(dir.join("documents"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| std::fs::read_to_string(p).unwrap().contains("ORIGINAL"))
        .unwrap();
    let text = std::fs::read_to_string(&doc).unwrap();
    std::fs::write(&doc, text.replace("ORIGINAL", "TAMPERED")).unwrap();

    let reopened = ps.open(&dir).await.unwrap();
    let mut project = reopened.write().await;
    assert!(project.is_read_only());
    assert!(matches!(
        project.integrity().issues.as_slice(),
        [IntegrityIssue::DocumentCorrupt { .. }]
    ));
    let err = project
        .save(vec![EntityChange::Remove(key)])
        .await
        .unwrap_err();
    assert!(err.to_string().contains("read-only"), "{err}");
}

#[tokio::test]
async fn a_handle_can_be_released_even_after_its_folder_vanished() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("p.dfproject");
    let ps = ProjectSystem::new();
    let handle = create(&ps, &dir).await;
    std::fs::remove_dir_all(&dir).unwrap();

    let err = ps.open(&dir).await.unwrap_err();
    assert!(
        matches!(err, ProjectSystemError::PathUnresolvable(_)),
        "got {err:?}"
    );
    assert_eq!(ps.release(handle).await, Release::Closed);
    assert_eq!(live(&ps), 0);
}

#[tokio::test]
async fn debug_output_never_waits_on_the_project_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let ps = ProjectSystem::new();
    let handle = create(&ps, &tmp.path().join("p")).await;
    let _writer = handle.write().await; // exclusive access is held right now

    let text = tokio::time::timeout(std::time::Duration::from_secs(2), async {
        format!("{handle:?} / {ps:?}")
    })
    .await
    .expect("Debug must not block while a writer holds the Project");
    assert!(text.contains("ProjectHandle"), "{text}");
}
