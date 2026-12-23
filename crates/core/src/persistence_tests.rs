use super::{
    Journey, LocalStateEraseSelection, LocalStatePaths, Scoreboard, erase_journal_file,
    erase_local_state, erase_project_file, import_project_file, inspect_local_state,
    keep_project_file, load_journey_file, load_scoreboard_file, persist_app_preferences_file,
    persist_journey_delta, read_app_preferences_file, read_app_preferences_snapshot,
    record_journal_file, record_score_file, remove_persisted_file, resolve_local_state_paths_with,
    try_load_project_file,
};

#[cfg(unix)]
#[test]
fn private_state_permissions_ignore_umask() {
    use std::os::unix::fs::PermissionsExt;
    if std::env::var_os("NUMINOUS_PRIVATE_MODE_CHILD").is_none() {
        let status = std::process::Command::new("/bin/sh")
            .args(["-c", "umask 000; exec \"$1\" --exact persistence::tests::private_state_permissions_ignore_umask", "permission-test"])
            .arg(std::env::current_exe().unwrap())
            .env("NUMINOUS_PRIVATE_MODE_CHILD", "1")
            .status().unwrap();
        assert!(status.success());
        return;
    }
    let root = temp_file("private-mode-directory");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("state");
    let assert_private = |path: &std::path::Path| {
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    };
    let (temp, file) = super::allocate_temp_file(&path).unwrap();
    assert_private(&temp);
    drop(file);
    std::fs::remove_file(temp).unwrap();
    super::atomic_write(&path, b"original").unwrap();
    assert_private(&path);
    super::atomic_write(&path, b"replacement").unwrap();
    assert_private(&path);
    assert_eq!(std::fs::read(&path).unwrap(), b"replacement");
    for append in [false, true] {
        let target = root.join(if append { "diagnostic" } else { "cairn" });
        std::fs::write(&target, b"before").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o666)).unwrap();
        if append {
            super::append_crash_log_file(&target, "after").unwrap();
        } else {
            super::append_local_file_bounded(&target, b"after", 100).unwrap();
        }
        assert_private(&target);
        assert_eq!(std::fs::read(&target).unwrap(), b"beforeafter");
    }
    let lock = super::PersistLock::acquire(&path).unwrap();
    assert_private(&super::lock_path_for(&path));
    drop(lock);
    std::fs::remove_dir_all(root).unwrap();
}
use crate::{AppPreferences, Era, WindowModePreference};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
#[cfg(windows)]
use std::sync::{Arc, atomic::AtomicBool};
use std::thread;
use std::time::Duration;

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn resolved_paths(values: &[(&str, &str)]) -> LocalStatePaths {
    let environment: BTreeMap<&str, OsString> = values
        .iter()
        .map(|&(name, value)| (name, OsString::from(value)))
        .collect();
    resolve_local_state_paths_with(|name| environment.get(name).cloned())
}

#[test]
fn one_state_resolver_owns_home_precedence_and_default_names() {
    let paths = resolved_paths(&[("HOME", "home"), ("USERPROFILE", "profile")]);
    assert_eq!(paths.journey, PathBuf::from("home/.numinous-journey"));
    assert_eq!(paths.scores, PathBuf::from("home/.numinous-scores"));
    assert_eq!(paths.cairn, PathBuf::from("home/.numinous-cairn"));
    assert_eq!(paths.journal, PathBuf::from("home/.numinous-journal"));
    assert_eq!(paths.project, PathBuf::from("home/.numinous-project"));
    assert_eq!(
        paths.preferences,
        PathBuf::from("home/.numinous-preferences")
    );
    assert_eq!(paths.radio_cache, PathBuf::from("home/.numinous-radio"));
    assert_eq!(paths.crash_log, PathBuf::from("home/.numinous-crash.log"));

    let profile = resolved_paths(&[("USERPROFILE", "profile")]);
    assert_eq!(profile.journey, PathBuf::from("profile/.numinous-journey"));

    let current = resolved_paths(&[]);
    assert_eq!(current.journey, PathBuf::from("./.numinous-journey"));
}

#[test]
fn individual_overrides_do_not_move_unrelated_or_user_owned_paths() {
    let paths = resolved_paths(&[
        ("HOME", "home"),
        ("NUMINOUS_JOURNEY", "custom/journey"),
        ("NUMINOUS_SCORES", "custom/scores"),
        ("NUMINOUS_CAIRN", "custom/cairn"),
        ("NUMINOUS_JOURNAL", "custom/journal"),
        ("NUMINOUS_PROJECT", "custom/project"),
        ("NUMINOUS_PREFERENCES", "custom/preferences"),
        ("NUMINOUS_RADIO", "user/soundtrack"),
    ]);
    assert_eq!(paths.journey, PathBuf::from("custom/journey"));
    assert_eq!(paths.scores, PathBuf::from("custom/scores"));
    assert_eq!(paths.cairn, PathBuf::from("custom/cairn"));
    assert_eq!(paths.journal, PathBuf::from("custom/journal"));
    assert_eq!(paths.project, PathBuf::from("custom/project"));
    assert_eq!(paths.preferences, PathBuf::from("custom/preferences"));
    assert_eq!(paths.radio_cache, PathBuf::from("home/.numinous-radio"));
    assert_eq!(
        paths.protected_radio_source,
        Some(PathBuf::from("user/soundtrack"))
    );
    assert_eq!(paths.crash_log, PathBuf::from("home/.numinous-crash.log"));
}

struct LiveChild(std::process::Child);

impl LiveChild {
    fn spawn() -> Self {
        #[cfg(windows)]
        let mut command = {
            let mut command = Command::new("ping");
            command.args(["-n", "30", "127.0.0.1"]);
            command
        };
        #[cfg(not(windows))]
        let mut command = {
            let mut command = Command::new("sleep");
            command.arg("30");
            command
        };
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        Self(command.spawn().expect("spawn live child"))
    }

    fn id(&self) -> u32 {
        self.0.id()
    }

    fn stop_and_wait(&mut self) {
        if self.0.try_wait().expect("inspect live child").is_none() {
            self.0.kill().expect("stop live child");
        }
        self.0.wait().expect("reap live child");
    }
}

impl Drop for LiveChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "numinous_persistence_{name}_{}_{}.txt",
        std::process::id(),
        TEST_COUNTER.fetch_add(1, Ordering::Relaxed)
    ))
}

/// A private directory, so erasure can bound its sibling scan.
struct IsolatedStore {
    root: PathBuf,
}

impl IsolatedStore {
    fn new(name: &str) -> Self {
        let root = temp_file(name).with_extension("");
        std::fs::create_dir(&root).expect("isolated store");
        Self { root }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
}

impl Drop for IsolatedStore {
    fn drop(&mut self) {
        if let Ok(entries) = std::fs::read_dir(&self.root) {
            for entry in entries.flatten() {
                let path = entry.path();
                // `is_file` follows a symlink. A link whose target is already
                // gone would then be left behind and the directory would not
                // be removed. Remove the link itself.
                let removable = std::fs::symlink_metadata(&path)
                    .map(|metadata| {
                        metadata.file_type().is_file() || metadata.file_type().is_symlink()
                    })
                    .unwrap_or(false);
                if removable {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
        let _ = std::fs::remove_dir(&self.root);
    }
}

/// Plant a file symlink. A local account without the privilege skips the
/// test. A GitHub-hosted runner is expected to be able to create the link,
/// so a failure there is a real failure.
fn try_plant_file_symlink(target: &std::path::Path, link: &std::path::Path) -> bool {
    let planted = {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link)
        }
        #[cfg(windows)]
        {
            std::os::windows::fs::symlink_file(target, link)
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = (target, link);
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "file symlinks are not available",
            ))
        }
    };
    match planted {
        Ok(()) => true,
        Err(error) if local_account_cannot_plant_symlink(&error) => false,
        Err(error) => panic!("could not plant a file symlink: {error}"),
    }
}

/// Windows reports a missing symlink privilege as os error 1314, which is
/// not permission denied. A hosted runner must not skip.
fn local_account_cannot_plant_symlink(error: &io::Error) -> bool {
    if std::env::var_os("GITHUB_ACTIONS").is_some() {
        return false;
    }
    if matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported
    ) {
        return true;
    }
    cfg!(windows) && error.raw_os_error() == Some(1314)
}

#[test]
fn appending_creates_a_regular_file_and_refuses_a_directory() {
    let root = IsolatedStore::new("append_ordinary");
    let path = root.path("state");
    super::append_local_file_bounded(&path, b"hello", 100).expect("create");
    super::append_local_file_bounded(&path, b"!", 100).expect("append");
    assert_eq!(std::fs::read(&path).expect("read"), b"hello!");
    let dir = root.path("nested");
    std::fs::create_dir(&dir).expect("directory");
    let error = super::append_local_file_bounded(&dir, b"no", 100)
        .expect_err("a directory is not a state file");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(
        std::fs::read_dir(&dir)
            .expect("directory remains")
            .next()
            .is_none()
    );
}

#[test]
fn appending_private_state_through_a_symlink_does_not_touch_the_target() {
    let root = IsolatedStore::new("symlink_append");
    for (name, diagnostic) in [("state", false), ("diagnostic", true)] {
        let target = root.path(&format!("{name}-target"));
        let link = root.path(name);
        std::fs::write(&target, b"secret").expect("target");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o666))
                .expect("loosen target mode");
        }
        if !try_plant_file_symlink(&target, &link) {
            return;
        }
        let error = if diagnostic {
            super::append_crash_log_file(&link, "after")
                .expect_err("diagnostic append must refuse the symlink")
        } else {
            super::append_local_file_bounded(&link, b"after", 100)
                .expect_err("state append must refuse the symlink")
        };
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
        assert!(
            error.to_string().contains("symlink"),
            "the refusal should name the symlink: {error}"
        );
        assert_eq!(std::fs::read(&target).expect("target bytes"), b"secret");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&target)
                    .expect("target metadata")
                    .permissions()
                    .mode()
                    & 0o777,
                0o666,
                "tightening permissions must not follow the symlink"
            );
        }
        assert!(
            std::fs::symlink_metadata(&link)
                .expect("link metadata")
                .file_type()
                .is_symlink()
        );
    }
}

#[test]
fn replacing_private_state_through_a_symlink_leaves_the_target_intact() {
    let root = IsolatedStore::new("symlink_replace");
    let target = root.path("target");
    let link = root.path("state");
    std::fs::write(&target, b"secret").expect("target");
    if !try_plant_file_symlink(&target, &link) {
        return;
    }
    super::atomic_write(&link, b"replaced").expect("replace the state path");
    assert_eq!(
        std::fs::read(&target).expect("target bytes"),
        b"secret",
        "replacement must not follow the symlink"
    );
    let metadata = std::fs::symlink_metadata(&link).expect("state path");
    assert!(metadata.file_type().is_file());
    assert!(!metadata.file_type().is_symlink());
    assert_eq!(std::fs::read(&link).expect("new state"), b"replaced");
}

fn local_state_paths(root: &std::path::Path) -> LocalStatePaths {
    LocalStatePaths {
        journey: root.join("journey.txt"),
        scores: root.join("scores.txt"),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    }
}

fn portable_route_question(question: &str) -> crate::ProjectDocument {
    let parent = crate::RouteCreation::new(
        crate::route_workbench::RouteWorkbench::first_town()
            .town()
            .clone(),
    )
    .unwrap();
    let mut network = parent.town().clone();
    network.roads[3].road.cost = 5;
    let child = parent.remix(network).unwrap();
    crate::ProjectDocument::from_draft(&crate::ProjectDraft {
        recorded_at_utc: 7,
        question: question.into(),
        next: crate::ProjectNext::OpenRoute {
            capsule: child.to_capsule(),
        },
        rooms: vec!["route-lab".into()],
        evidence: Vec::new(),
        creation: Some(child.to_capsule()),
    })
    .unwrap()
}

#[test]
fn portable_document_export_is_immutable_and_open_does_not_keep() {
    use super::{ProjectDocumentExport, export_project_document_file, read_project_document_file};
    let store = IsolatedStore::new("portable_document_export");
    let path = store.path("question.nump");
    let chain = store.path("projects.txt");
    let journal = store.path("journal.txt");
    std::fs::write(&journal, b"existing journal bytes").unwrap();
    let document = portable_route_question("Can this delivery order be improved?");
    assert_eq!(
        export_project_document_file(&path, &document).unwrap(),
        ProjectDocumentExport::Created
    );
    let bytes = std::fs::read(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    let opened = read_project_document_file(&path).unwrap();
    assert_eq!(opened.identity_hex(), document.identity_hex());
    let preview = opened.preview(&crate::Journal::new(), crate::ReceiptCheck::NotSupplied);
    assert!(preview.will_return && preview.not_applied);
    assert_eq!(preview.revision_id, 0);
    assert!(!chain.exists());
    assert_eq!(std::fs::read(&journal).unwrap(), b"existing journal bytes");
    assert_eq!(
        export_project_document_file(&path, &opened).unwrap(),
        ProjectDocumentExport::AlreadyPresent
    );
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    let different = portable_route_question("Another question");
    assert_eq!(
        export_project_document_file(&path, &different)
            .unwrap_err()
            .kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(
        import_project_file(&chain, &opened.to_document(), 10, None, false).unwrap(),
        crate::ProjectStore::NeedsConfirm
    );
    assert!(!chain.exists());
    assert!(matches!(
        import_project_file(&chain, &opened.to_document(), 11, None, true).unwrap(),
        crate::ProjectStore::Appended { revision_id: 1, .. }
    ));
    let kept_bytes = std::fs::read(&chain).unwrap();
    assert!(matches!(
        import_project_file(&chain, &opened.to_document(), 12, None, true).unwrap(),
        crate::ProjectStore::AlreadyPresent { .. }
    ));
    assert_eq!(std::fs::read(&chain).unwrap(), kept_bytes);
    assert_eq!(
        try_load_project_file(&chain)
            .unwrap()
            .revision(1)
            .unwrap()
            .identity_hex(),
        document.identity_hex()
    );
    assert_eq!(std::fs::read_dir(&store.root).unwrap().count(), 3);
}

#[test]
fn portable_document_reads_are_bounded_and_refuse_chains_without_mutation() {
    use super::{export_project_document_file, read_project_document_file};
    let store = IsolatedStore::new("portable_document_admission");
    let path = store.path("input.nump");
    assert_eq!(
        read_project_document_file(&path).unwrap_err().kind(),
        io::ErrorKind::NotFound
    );
    assert!(!path.exists());
    let document = portable_route_question("A received question");
    for bytes in [
        b"numinous-project-v2\n".to_vec(),
        b"NUMINOUS_PROJECT 99\n".to_vec(),
        vec![0xff, 0xfe],
        vec![b'x'; crate::MAX_PROJECT_FILE_BYTES as usize],
        vec![b'x'; crate::MAX_PROJECT_FILE_BYTES as usize + 1],
        document
            .to_document()
            .replace("NUMINOUS_ROUTE 1", "NUMINOUS_ROUTE 99")
            .into_bytes(),
    ] {
        std::fs::write(&path, &bytes).unwrap();
        assert!(read_project_document_file(&path).is_err());
        assert!(export_project_document_file(&path, &document).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read_dir(&store.root).unwrap().count(), 1);
    }
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(export_project_document_file(&path, &document).is_err());
    assert_eq!(std::fs::read_dir(&store.root).unwrap().count(), 1);
    std::fs::remove_dir(&path).unwrap();
}

#[test]
fn portable_document_concurrent_exports_publish_one_complete_immutable_file() {
    use super::{ProjectDocumentExport, export_project_document_file, read_project_document_file};
    for same_question in [true, false] {
        let store = IsolatedStore::new("portable_document_concurrent");
        let path = store.path("question.nump");
        let first = portable_route_question("Question one");
        let second = if same_question {
            first.clone()
        } else {
            portable_route_question("Question two")
        };
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let handles = [first.clone(), second.clone()].map(|document| {
            let path = path.clone();
            let barrier = barrier.clone();
            thread::spawn(move || {
                barrier.wait();
                export_project_document_file(&path, &document)
            })
        });
        let outcomes = handles.map(|handle| handle.join().unwrap());
        assert_eq!(
            outcomes
                .iter()
                .filter(|result| matches!(result, Ok(ProjectDocumentExport::Created)))
                .count(),
            1
        );
        if same_question {
            assert_eq!(
                outcomes
                    .iter()
                    .filter(|result| matches!(result, Ok(ProjectDocumentExport::AlreadyPresent)))
                    .count(),
                1
            );
        } else {
            assert_eq!(outcomes.iter().filter(|result| matches!(result, Err(error) if error.kind() == io::ErrorKind::AlreadyExists)).count(), 1);
        }
        let actual = read_project_document_file(&path).unwrap().to_document();
        assert!(actual == first.to_document() || actual == second.to_document());
        assert_eq!(std::fs::read_dir(&store.root).unwrap().count(), 1);
    }
}

#[test]
fn complete_local_erasure_inventory_covers_every_managed_store() {
    let root = temp_file("complete_local_erasure").with_extension("");
    let paths = LocalStatePaths {
        journey: root.join("journey.txt"),
        scores: root.join("scores.txt"),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    };
    std::fs::create_dir_all(&paths.radio_cache).expect("fixture directories");
    std::fs::write(
        &paths.journey,
        b"visited lorenz\nwins 1\nsecrets 2\nplays 3\n",
    )
    .expect("journey fixture");
    std::fs::write(&paths.scores, b"50\tmunch seed:1 board:0\n").expect("score fixture");
    std::fs::write(&paths.cairn, b"a tester\tthere is no last prime\n").expect("cairn fixture");
    std::fs::write(&paths.journal, b"one opted-in experience\n").expect("journal fixture");
    persist_app_preferences_file(&paths.preferences, AppPreferences::default())
        .expect("preferences fixture");
    std::fs::write(paths.radio_cache.join("trance-001.wav"), b"RIFFfixture")
        .expect("radio fixture");
    std::fs::write(&paths.crash_log, b"bounded crash receipt").expect("crash fixture");
    let journey_temp = root.join(".journey.txt.999.1.tmp");
    std::fs::write(&journey_temp, b"orphaned partial state").expect("temp fixture");
    let cache_temp = root.join(".radio.999.1.tmp");
    std::fs::write(&cache_temp, b"orphaned partial track").expect("cache temp fixture");

    let before = inspect_local_state(&paths).expect("inspect complete fixture");
    assert_eq!(before.journey.rooms_entered, 1);
    assert_eq!(before.journey.wins, 1);
    assert_eq!(before.scores.entries, 1);
    assert_eq!(before.cairn.local_drafts, 1);
    assert!(before.journal.exists);
    assert!(before.journal.managed_file);
    assert!(before.preferences.exists);
    assert!(before.preferences.managed_file);
    assert_eq!(before.radio_cache.files, 1);
    assert_eq!(before.radio_cache.unexpected_entries, 0);
    assert_eq!(before.radio_cache.sidecar_files, 1);
    assert_eq!(before.journey.file.sidecar_files, 1);
    assert!(before.total_managed_bytes() > 0);

    let after =
        erase_local_state(&paths, LocalStateEraseSelection::complete()).expect("complete erasure");
    assert_eq!(after.total_managed_bytes(), 0);
    assert_eq!(after.managed_residue_count(), 0);
    for path in [
        &paths.journey,
        &paths.scores,
        &paths.cairn,
        &paths.journal,
        &paths.preferences,
        &paths.radio_cache,
        &paths.crash_log,
    ] {
        assert!(!path.exists(), "{} must be absent", path.display());
    }
    assert!(!journey_temp.exists(), "orphan state temp must be absent");
    assert!(!cache_temp.exists(), "orphan cache temp must be absent");
    let _ = std::fs::remove_dir(&root);
}

#[test]
fn preferences_are_bounded_atomic_and_preserve_invalid_existing_state() {
    let path = temp_file("preferences");
    let preferences = AppPreferences {
        volume_percent: 65,
        music_volume_percent: 40,
        room_volume_percent: 90,
        effect_volume_percent: 0,
        muted: true,
        era: Era::EightBit,
        window_mode: WindowModePreference::Borderless,
        study_locale: "haw".parse().unwrap(),
        study_text_size: crate::StudyTextSize::Large,
        interface_text_size: crate::StudyTextSize::ExtraLarge,
    };

    assert_eq!(
        read_app_preferences_file(&path).expect("missing preferences use defaults"),
        AppPreferences::default()
    );
    let missing = read_app_preferences_snapshot(&path).expect("first-run snapshot");
    assert_eq!(missing.source, crate::PreferencesSource::Defaults);
    assert!(!path.exists(), "inspection must not create preferences");
    persist_app_preferences_file(&path, preferences.clone()).expect("persist preferences");
    let saved = read_app_preferences_snapshot(&path).expect("saved snapshot");
    assert_eq!(saved.source, crate::PreferencesSource::Saved);
    assert_eq!(saved.preferences, preferences);
    assert_eq!(
        read_app_preferences_file(&path).expect("read preferences"),
        preferences
    );

    std::fs::write(&path, b"broken preferences\n").expect("malformed fixture");
    assert_eq!(
        read_app_preferences_snapshot(&path).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    let error = persist_app_preferences_file(&path, AppPreferences::default())
        .expect_err("malformed state must not be overwritten");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        std::fs::read(&path).expect("malformed state remains"),
        b"broken preferences\n"
    );
    std::fs::remove_file(path).expect("fixture cleanup");
}

#[test]
fn local_inventory_reports_absolute_resolved_paths() {
    let relative_root = PathBuf::from(format!(
        ".numinous_inventory_paths_{}_{}",
        std::process::id(),
        TEST_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let paths = LocalStatePaths {
        journey: relative_root.join("journey.txt"),
        scores: relative_root.join("scores.txt"),
        cairn: relative_root.join("cairn.txt"),
        journal: relative_root.join("journal.txt"),
        project: relative_root.join("project.txt"),
        preferences: relative_root.join("preferences.txt"),
        radio_cache: relative_root.join("radio"),
        protected_radio_source: None,
        crash_log: relative_root.join("crash.log"),
    };

    let inventory = inspect_local_state(&paths).expect("inspect relative paths");

    for path in [
        &inventory.journey.file.path,
        &inventory.scores.file.path,
        &inventory.cairn.file.path,
        &inventory.journal.path,
        &inventory.preferences.path,
        &inventory.radio_cache.path,
        &inventory.crash_log.path,
    ] {
        assert!(path.is_absolute(), "{} must be absolute", path.display());
    }
    assert!(!relative_root.exists(), "inventory must not create state");
}

#[test]
fn radio_cache_inventory_includes_and_releases_transaction_sidecars() {
    let root = temp_file("cache_sidecar_inventory").with_extension("");
    let paths = LocalStatePaths {
        journey: root.join("journey.txt"),
        scores: root.join("scores.txt"),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    };
    let guard = super::lock_local_state(&paths.radio_cache).expect("cache writer lock");

    let while_locked = inspect_local_state(&paths).expect("inspect held cache lock");
    assert_eq!(while_locked.radio_cache.sidecar_files, 1);
    assert!(while_locked.radio_cache.sidecar_bytes > 0);
    assert_eq!(while_locked.managed_residue_count(), 1);

    guard.release().expect("checked cache lock release");
    let released = inspect_local_state(&paths).expect("inspect released cache lock");
    assert_eq!(released.radio_cache.sidecar_files, 0);
    assert_eq!(released.radio_cache.sidecar_bytes, 0);
    assert_eq!(released.managed_residue_count(), 0);
    std::fs::remove_dir(&root).expect("fixture cleanup");
}

#[test]
fn local_inventory_discloses_unexpected_store_objects_and_cache_entries() {
    let root = temp_file("unexpected_inventory_objects").with_extension("");
    let paths = local_state_paths(&root);
    std::fs::create_dir_all(&paths.journey).expect("Journey directory fixture");
    std::fs::create_dir(&paths.scores).expect("score directory fixture");
    std::fs::create_dir(&paths.cairn).expect("Cairn directory fixture");
    std::fs::write(&paths.radio_cache, b"not a cache directory").expect("cache file fixture");

    let file_cache = inspect_local_state(&paths).expect("inspect unexpected objects");
    assert!(!file_cache.journey.file.managed_file);
    assert_eq!(file_cache.journey.rooms_entered, 0);
    assert!(!file_cache.scores.file.managed_file);
    assert_eq!(file_cache.scores.entries, 0);
    assert!(!file_cache.cairn.file.managed_file);
    assert_eq!(file_cache.cairn.local_drafts, 0);
    assert!(file_cache.radio_cache.exists);
    assert_eq!(file_cache.radio_cache.files, 0);
    assert_eq!(file_cache.radio_cache.unexpected_entries, 1);

    std::fs::remove_file(&paths.radio_cache).expect("replace cache fixture");
    std::fs::create_dir(&paths.radio_cache).expect("cache directory fixture");
    std::fs::write(paths.radio_cache.join("trance-001.wav"), b"RIFF")
        .expect("managed track fixture");
    std::fs::write(paths.radio_cache.join("notes.txt"), b"not managed")
        .expect("unmanaged cache fixture");
    let mixed_cache = inspect_local_state(&paths).expect("inspect mixed cache");
    assert_eq!(mixed_cache.radio_cache.files, 1);
    assert_eq!(mixed_cache.radio_cache.bytes, 4);
    assert_eq!(mixed_cache.radio_cache.unexpected_entries, 1);
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn complete_erasure_is_idempotent_when_every_store_is_absent() {
    let root = temp_file("absent_complete_erasure").with_extension("");
    let paths = local_state_paths(&root);

    let residue = erase_local_state(&paths, LocalStateEraseSelection::complete())
        .expect("erase absent state");

    assert_eq!(residue.managed_residue_count(), 0);
    assert_eq!(residue.total_managed_bytes(), 0);
    std::fs::remove_dir(&root).expect("lock parent cleanup");
}

#[test]
fn non_file_journey_temporary_blocks_every_selected_mutation() {
    let root = temp_file("journey_temp_directory").with_extension("");
    let paths = local_state_paths(&root);
    std::fs::create_dir_all(root.join(".journey.txt.7.9.tmp")).expect("unexpected temp directory");
    std::fs::write(&paths.scores, b"20\tfixture\n").expect("score fixture");

    let error = erase_local_state(&paths, LocalStateEraseSelection::complete())
        .expect_err("unexpected Journey temp must fail closed");

    assert_eq!(error.target(), "journey");
    assert!(std::error::Error::source(&error).is_some());
    assert!(error.to_string().contains("temporary file"));
    assert_eq!(
        std::fs::read(&paths.scores).expect("score remains"),
        b"20\tfixture\n"
    );
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn non_file_cache_temporary_blocks_every_selected_mutation() {
    let root = temp_file("cache_temp_directory").with_extension("");
    let paths = local_state_paths(&root);
    std::fs::create_dir_all(root.join(".radio.7.9.tmp")).expect("unexpected cache temp directory");
    std::fs::write(&paths.journey, b"plays 4\n").expect("Journey fixture");

    let error = erase_local_state(
        &paths,
        LocalStateEraseSelection {
            journey: true,
            scores: false,
            cairn: false,
            journal: false,
            project: false,
            preferences: false,
            radio_cache: true,
            crash_log: false,
        },
    )
    .expect_err("unexpected cache temp must fail closed");

    assert_eq!(error.target(), "radio cache");
    assert_eq!(
        std::fs::read(&paths.journey).expect("Journey remains"),
        b"plays 4\n"
    );
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn generated_radio_accepts_only_the_canonical_positive_station_names() {
    use super::radio_tracks::generated_track;
    for name in [
        "trance-001.wav",
        "chill-010.wav",
        "arcade-999.wav",
        "trance-1000.wav",
    ] {
        assert!(generated_track(name.as_ref()).is_some(), "{name}");
    }
    for name in [
        "trance-1.wav",
        "trance-00.wav",
        "trance-000.wav",
        "trance-0001.wav",
        "trance-+01.wav",
        "chill-10000.mp3",
        "station-001.wav",
        "arcade-001.WAV",
        "trance-999999999999999999999999.wav",
        "trance-1a1.wav",
    ] {
        assert!(generated_track(name.as_ref()).is_none(), "{name}");
    }
    let store = IsolatedStore::new("radio_name_ownership");
    let dir = store.path("radio");
    std::fs::create_dir(&dir).unwrap();
    let notes = dir.join("trance-1.wav");
    std::fs::write(&notes, b"personal recording").unwrap();
    std::fs::write(dir.join("trance-001.wav"), b"generated recording").unwrap();
    let inventory = super::inspect_managed_cache(&dir).unwrap();
    assert_eq!((inventory.files, inventory.unexpected_entries), (1, 1));
    assert!(super::remove_managed_cache_locked(&dir).is_err());
    assert_eq!(std::fs::read(&notes).unwrap(), b"personal recording");
    std::fs::remove_file(notes).unwrap();

    let stage = dir.join(".numinous-recording.27.4.tmp");
    std::fs::write(stage, b"recoverable audio").unwrap();
    let lookalike = dir.join(".numinous-recording.027.4.tmp");
    std::fs::write(&lookalike, b"unrelated").unwrap();
    let inventory = super::inspect_managed_cache(&dir).unwrap();
    assert_eq!(
        (
            inventory.files,
            inventory.sidecar_files,
            inventory.unexpected_entries
        ),
        (1, 1, 1)
    );
    assert_eq!(inventory.sidecar_bytes, 17);
    assert!(super::remove_managed_cache_locked(&dir).is_err());
    assert_eq!(std::fs::read(&lookalike).unwrap(), b"unrelated");
    std::fs::remove_file(lookalike).unwrap();
    super::remove_managed_cache_locked(&dir).unwrap();
    assert!(!dir.exists());
}

#[test]
fn generated_radio_appends_after_gaps_and_preserves_unexpected_collisions() {
    use super::radio_tracks::{SAMPLE_WAV, next_number, publish};
    use std::io::Write;
    let store = IsolatedStore::new("radio_append");
    let dir = store.path("radio");
    assert_eq!(next_number(&dir, "trance").unwrap(), 1);
    assert!(next_number(&dir, "unknown").is_err());
    std::fs::create_dir(&dir).unwrap();
    for name in [
        "trance-001.wav",
        "trance-003.wav",
        "trance-0009.wav",
        "chill-096.wav",
    ] {
        std::fs::write(dir.join(name), b"old").unwrap();
    }
    assert_eq!(next_number(&dir, "trance").unwrap(), 4);
    let collision = dir.join("trance-004.wav");
    let assigned = publish(&dir, "trance", |file| {
        std::fs::write(&collision, b"another file appeared")?;
        file.write_all(SAMPLE_WAV)
    })
    .unwrap();
    assert_eq!(assigned, dir.join("trance-005.wav"));
    assert_eq!(std::fs::read(&assigned).unwrap(), *SAMPLE_WAV);
    assert_eq!(std::fs::read(&collision).unwrap(), b"another file appeared");
    assert_eq!(std::fs::read(dir.join("trance-003.wav")).unwrap(), b"old");

    assert!(
        publish(&dir, "trance", |file| {
            file.write_all(b"partial header")?;
            Err(std::io::Error::other("encoder stopped"))
        })
        .is_err()
    );
    assert_eq!(next_number(&dir, "trance").unwrap(), 6);
    assert_eq!(super::inspect_managed_cache(&dir).unwrap().sidecar_files, 0);
    let ceiling = format!("trance-{}.wav", usize::MAX);
    std::fs::write(dir.join(format!("trance-{}.wav", usize::MAX - 1)), b"old").unwrap();
    let error = publish(&dir, "trance", |file| {
        std::fs::write(dir.join(&ceiling), b"occupied")?;
        file.write_all(SAMPLE_WAV)
    })
    .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    let retained = std::fs::read_dir(&dir)
        .unwrap()
        .map(Result::unwrap)
        .find(|entry| super::radio_tracks::is_stage(&entry.file_name()))
        .unwrap();
    assert_eq!(std::fs::read(retained.path()).unwrap(), *SAMPLE_WAV);
    assert_eq!(std::fs::read(dir.join(&ceiling)).unwrap(), b"occupied");
    assert!(next_number(&dir, "trance").is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn simultaneous_radio_writers_keep_each_completed_recording() {
    use std::io::Write;
    let store = IsolatedStore::new("radio_concurrent_publish");
    let dir = store.path("radio");
    let start = std::sync::Barrier::new(4);
    std::thread::scope(|scope| {
        let dir = &dir;
        let start = &start;
        for sample in 1..=4 {
            scope.spawn(move || {
                start.wait();
                let mut wav = *super::radio_tracks::SAMPLE_WAV;
                wav[44] = sample;
                let path = super::radio_tracks::publish(dir, "arcade", |file| file.write_all(&wav))
                    .unwrap();
                assert_eq!(std::fs::read(path).unwrap(), wav);
            });
        }
    });
    let mut samples: Vec<_> = (1..=4)
        .map(|index| std::fs::read(dir.join(format!("arcade-{index:03}.wav"))).unwrap()[44])
        .collect();
    samples.sort_unstable();
    assert_eq!(samples, [1, 2, 3, 4]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_parent_has_no_orphan_temporaries() {
    let root = temp_file("missing_temp_parent").with_extension("");
    let path = root.join("nested").join("journey.txt");

    let temps = super::orphan_temp_files(&path).expect("missing parent is empty");

    assert!(temps.is_empty());
    assert!(!root.exists());
}

#[test]
fn directory_targets_fail_both_managed_file_removal_contracts() {
    let root = temp_file("directory_removal_target").with_extension("");
    let target = root.join("journey.txt");
    std::fs::create_dir_all(&target).expect("directory target fixture");

    let managed_error = super::remove_managed_file_locked(&target)
        .expect_err("managed erasure must reject a directory");
    let legacy_error =
        remove_persisted_file(&target).expect_err("legacy file removal must reject a directory");

    assert_ne!(managed_error.kind(), io::ErrorKind::NotFound);
    assert_ne!(legacy_error.kind(), io::ErrorKind::NotFound);
    assert!(target.is_dir());
    std::fs::remove_dir_all(root).expect("fixture cleanup");
}

#[test]
fn cache_entry_cap_is_disclosed_and_blocks_erasure() {
    let root = temp_file("cache_entry_cap").with_extension("");
    let paths = local_state_paths(&root);
    std::fs::create_dir_all(&paths.radio_cache).expect("cache fixture");
    for number in 1..=super::MAX_MANAGED_CACHE_ENTRIES + 1 {
        std::fs::write(
            paths.radio_cache.join(format!("trance-{number:03}.wav")),
            b"R",
        )
        .expect("bounded cache fixture");
    }

    let inventory = inspect_local_state(&paths).expect("inspect capped cache");
    assert!(inventory.radio_cache.truncated);
    assert_eq!(
        inventory.radio_cache.files,
        super::MAX_MANAGED_CACHE_ENTRIES
    );
    let error = erase_local_state(
        &paths,
        LocalStateEraseSelection {
            journey: false,
            scores: false,
            cairn: false,
            journal: false,
            project: false,
            preferences: false,
            radio_cache: true,
            crash_log: false,
        },
    )
    .expect_err("oversized cache must fail closed");
    assert_eq!(error.target(), "radio cache");
    assert!(error.to_string().contains("entry cap"));
    assert!(paths.radio_cache.is_dir());
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn adjacent_entry_cap_is_disclosed_and_blocks_cleanup() {
    let root = temp_file("sidecar_entry_cap").with_extension("");
    let paths = local_state_paths(&root);
    std::fs::create_dir_all(&root).expect("fixture root");
    for index in 0..=super::MAX_MANAGED_SIDECARS {
        std::fs::write(root.join(format!("unrelated-{index}.txt")), b"x")
            .expect("bounded adjacent fixture");
    }

    let inventory = inspect_local_state(&paths).expect("inspect capped parent");
    assert!(inventory.journey.file.sidecar_scan_capped);
    assert!(inventory.radio_cache.sidecar_scan_capped);
    let error = erase_local_state(
        &paths,
        LocalStateEraseSelection {
            journey: true,
            scores: false,
            cairn: false,
            journal: false,
            project: false,
            preferences: false,
            radio_cache: false,
            crash_log: false,
        },
    )
    .expect_err("unbounded adjacent cleanup must fail closed");
    assert_eq!(error.target(), "journey");
    assert!(error.to_string().contains("could not bound"));
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn checked_lock_release_preserves_a_replacement_owner() {
    let root = temp_file("checked_replacement_lock").with_extension("");
    let paths = local_state_paths(&root);
    let guard = super::lock_local_state(&paths.crash_log).expect("owned lock");
    let lock_path = guard.inner.path.clone();
    std::fs::write(&lock_path, b"token replacement-owner\n").expect("replace lock owner");

    let error = guard
        .release()
        .expect_err("changed ownership must fail checked release");

    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(
        std::fs::read(&lock_path).expect("replacement remains"),
        b"token replacement-owner\n"
    );
    std::fs::remove_file(lock_path).expect("replacement cleanup");
    std::fs::remove_dir(root).expect("fixture cleanup");
}

#[test]
fn checked_lock_release_accepts_an_already_absent_owned_file() {
    let root = temp_file("checked_missing_lock").with_extension("");
    let paths = local_state_paths(&root);
    let guard = super::lock_local_state(&paths.crash_log).expect("owned lock");
    let lock_path = guard.inner.path.clone();
    std::fs::remove_file(lock_path).expect("simulate prior cleanup");

    guard.release().expect("missing lock is already clean");

    std::fs::remove_dir(root).expect("fixture cleanup");
}

#[test]
fn cache_erasure_fails_closed_on_a_non_directory_root() {
    let root = temp_file("unexpected_cache_entry").with_extension("");
    let paths = LocalStatePaths {
        journey: root.join("journey.txt"),
        scores: root.join("scores.txt"),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    };
    std::fs::create_dir_all(&root).expect("fixture root");
    std::fs::write(&paths.radio_cache, b"not a directory").expect("unexpected cache root");
    let error = erase_local_state(&paths, LocalStateEraseSelection::complete())
        .expect_err("non-directory cache root must block deletion");
    assert_eq!(error.target(), "radio cache");
    assert!(paths.radio_cache.is_file());
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn cache_erasure_preserves_unrecognized_regular_files() {
    let root = temp_file("unexpected_cache_file").with_extension("");
    let paths = LocalStatePaths {
        journey: root.join("journey.txt"),
        scores: root.join("scores.txt"),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    };
    std::fs::create_dir_all(&paths.radio_cache).expect("cache fixture");
    let unexpected = paths.radio_cache.join("notes.txt");
    std::fs::write(&unexpected, b"not generated audio").expect("unexpected fixture");
    let error = erase_local_state(&paths, LocalStateEraseSelection::complete())
        .expect_err("unrecognized file must block cache deletion");
    assert_eq!(error.target(), "radio cache");
    assert_eq!(
        std::fs::read(&unexpected).expect("unexpected file remains"),
        b"not generated audio"
    );
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[cfg(unix)]
#[test]
fn reads_accept_regular_targets_and_reject_special_entries_before_consuming_bytes() {
    use std::os::unix::fs::symlink;
    let root = IsolatedStore::new("regular_reads");
    let ordinary = root.path("ordinary");
    let link = root.path("selected");
    std::fs::write(&ordinary, b"plays 3\n").unwrap();
    symlink(&ordinary, &link).unwrap();
    assert_eq!(super::read_journey_file(&link).unwrap().plays, 3);
    let directory = root.path("directory");
    std::fs::create_dir(&directory).unwrap();
    assert_eq!(
        super::open_regular_file(&directory).unwrap_err().kind(),
        std::io::ErrorKind::InvalidInput
    );
    assert_eq!(
        super::read_journey_file(&directory).unwrap_err().kind(),
        std::io::ErrorKind::InvalidInput
    );
    assert_eq!(crate::cairn::local_bequest_count(&directory), 0);
    std::fs::remove_dir(directory).unwrap();

    let fifo = root.path("pending-stream");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    // Exercise the type gate independently of pipe scheduling.
    assert_eq!(
        super::require_regular(&fifo, &std::fs::metadata(&fifo).unwrap())
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::InvalidInput
    );
    #[cfg(target_os = "linux")]
    {
        // An open writer lets the read-open return even if the type guard
        // regresses. This check never waits for an absent pipe peer.
        let _peer = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&fifo)
            .unwrap();
        assert_eq!(
            super::open_regular_file(&fifo).unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
    }
    let lock = super::lock_path_for(&ordinary);
    std::fs::rename(&fifo, &lock).unwrap();
    assert_eq!(
        super::PersistLock::acquire(&ordinary).err().unwrap().kind(),
        std::io::ErrorKind::InvalidInput
    );
    assert!(!super::lock_is_recoverable(&lock));
    let recovery = super::recovery_path_for(&lock);
    std::fs::rename(&lock, &recovery).unwrap();
    assert_eq!(
        super::PersistLock::acquire(&ordinary).err().unwrap().kind(),
        std::io::ErrorKind::InvalidInput
    );
    std::fs::remove_file(recovery).unwrap();
}

#[test]
fn only_native_writer_names_are_temporary_state() {
    let root = IsolatedStore::new("writer_name_grammar");
    let owner = root.path("a.store");
    let emitted = super::temp_path_for(&owner);
    std::fs::write(&emitted, b"x").unwrap();
    assert_eq!(
        super::orphan_temp_files(&owner).unwrap(),
        std::slice::from_ref(&emitted)
    );
    std::fs::remove_file(emitted).unwrap();
    for (name, expected) in [
        (".a.store.4294967295.18446744073709551615.tmp", true),
        (".a.store.1.0.tmp", true),
        (".a.store.0.1.tmp", false),
        (".a.store.1.2.3.tmp", false),
        (".a.store.01.2.tmp", false),
        (".a.store.+1.2.tmp", false),
        (".a.store.2.01.tmp", false),
        (".a.store.4294967296.0.tmp", false),
        (".a.store.1.18446744073709551616.tmp", false),
        (".a.store.1.tmp", false),
        (".a.store.notes.tmp", false),
        (".a.store.1.2.TMP", false),
        (".another.1.2.tmp", false),
    ] {
        let file = root.path(name);
        std::fs::write(&file, b"x").unwrap();
        assert_eq!(
            super::orphan_temp_files(&owner).unwrap().contains(&file),
            expected,
            "{name}"
        );
        std::fs::remove_file(file).unwrap();
    }
}

#[test]
fn temporary_file_ownership_uses_the_volume_name_lookup() {
    for (written, configured) in [("Journey", "journey"), ("Möbius", "MÖbius")] {
        check_volume_temp_ownership(written, configured);
    }
}

fn check_volume_temp_ownership(written: &str, configured: &str) {
    let root = IsolatedStore::new("volume_temp_names");
    let original = root.path(written);
    let selected = root.path(configured);
    std::fs::write(&original, b"state").unwrap();
    let aliases = selected.exists();
    std::fs::remove_file(&original).unwrap();

    let orphan = root.path(&format!(".{written}.17.2.tmp"));
    std::fs::write(&orphan, b"orphan").unwrap();
    let near_misses = [
        format!(".{written}.17.3.TMP"),
        format!(".{written}.017.4.tmp"),
        ".other.17.2.tmp".to_owned(),
    ];
    for name in &near_misses {
        std::fs::write(root.path(name), b"preserved").unwrap();
    }
    assert_eq!(
        super::inspect_managed_file(&selected)
            .unwrap()
            .sidecar_files,
        usize::from(aliases),
    );
    super::remove_orphan_temp_files(&selected).unwrap();
    let orphan_listed = std::fs::read_dir(&root.root)
        .unwrap()
        .any(|entry| entry.unwrap().file_name() == orphan.file_name().unwrap());
    assert_eq!(orphan_listed, !aliases);
    for name in &near_misses {
        assert_eq!(std::fs::read(root.path(name)).unwrap(), b"preserved");
    }
}

#[test]
fn ambiguous_extension_spelling_preserves_entries_and_discloses_the_refusal() {
    let root = IsolatedStore::new("uncertain_temp_spelling");
    let owner = root.path("journey");
    let upper = root.path(".Journey.6.2.TMP");
    let other = root.path(".other.6.2.tmp");
    std::fs::write(&upper, b"original").unwrap();
    std::fs::write(&other, b"preserved").unwrap();
    let aliases = root.path(".journey.6.2.tmp").exists();
    let inventory = super::inspect_managed_file(&owner);
    let cleanup = super::remove_orphan_temp_files(&owner);
    if aliases {
        assert_eq!(inventory.unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert_eq!(cleanup.unwrap_err().kind(), io::ErrorKind::InvalidData);
    } else {
        assert_eq!(inventory.unwrap().sidecar_files, 0);
        cleanup.unwrap();
    }
    assert_eq!(std::fs::read(upper).unwrap(), b"original");
    assert_eq!(std::fs::read(other).unwrap(), b"preserved");
}

#[test]
fn cleanup_keeps_other_names_for_the_same_temporary_file() {
    let root = IsolatedStore::new("temp_hard_links");
    let owner = root.path("journey");
    let reserved = root.path(".journey.42.0.tmp");
    let other = root.path(".other.42.0.tmp");
    let differently_cased = root.path(".Journey.42.0.tmp");
    std::fs::write(&reserved, b"fixture").unwrap();
    std::fs::hard_link(&reserved, &other).unwrap();
    let distinct = !differently_cased.exists();
    if distinct {
        std::fs::hard_link(&reserved, &differently_cased).unwrap();
    }

    let inventory = super::inspect_managed_file(&owner).unwrap();
    assert_eq!((inventory.sidecar_files, inventory.sidecar_bytes), (1, 7));
    super::remove_orphan_temp_files(&owner).unwrap();
    assert!(!reserved.exists());
    assert_eq!(std::fs::read(other).unwrap(), b"fixture");
    if distinct {
        assert_eq!(std::fs::read(differently_cased).unwrap(), b"fixture");
    }
}

#[cfg(unix)]
#[test]
fn sidecar_names_preserve_the_original_unix_bytes() {
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    let store = Path::new(std::ffi::OsStr::from_bytes(b"state-\xff"));
    let other = Path::new(std::ffi::OsStr::from_bytes(b"state-\xfe"));
    let owned = super::temp_name(store, 17, 42);
    assert_eq!(owned.as_bytes(), b".state-\xff.17.42.tmp");
    assert_ne!(owned, super::temp_name(other, 17, 42));
    assert_eq!(
        super::lock_path_for(store).as_os_str().as_bytes(),
        b"state-\xff.lock"
    );
}

#[test]
fn inventory_and_erasure_preserve_differently_named_native_sidecars() {
    use std::ffi::OsStr;
    let root = IsolatedStore::new("native_names");
    let names = (OsStr::new("state-π"), OsStr::new("state-λ"));
    #[cfg(unix)]
    let names = {
        use std::os::unix::ffi::OsStrExt;
        let bytes = (
            OsStr::from_bytes(b"state-\xff"),
            OsStr::from_bytes(b"state-\xfe"),
        );
        // Some Unix volumes only admit UTF-8 names. Exercise cleanup on
        // names this volume accepts; the byte grammar is tested above.
        let probe = root.root.join(bytes.0);
        if let Ok(file) = std::fs::File::create_new(&probe) {
            drop(file);
            std::fs::remove_file(probe).unwrap();
            bytes
        } else {
            names
        }
    };
    let store = root.root.join(names.0);
    let other = root.root.join(names.1);
    let owned = root.root.join(super::temp_name(&store, 17, 42));
    let unrelated = root.root.join(super::temp_name(&other, 17, 42));
    for path in [&owned, &unrelated, &super::lock_path_for(&other)] {
        std::fs::write(path, b"fixture").unwrap();
    }
    assert_eq!(
        super::inspect_managed_file(&store).unwrap().sidecar_files,
        1
    );
    super::remove_orphan_temp_files(&store).unwrap();
    assert!(!owned.exists());
    assert!(unrelated.is_file() && super::lock_path_for(&other).is_file());
}

#[cfg(unix)]
#[test]
fn independent_symlink_entries_keep_their_resolved_cache_boundaries() {
    let root = IsolatedStore::new("linked_targets");
    let cache = root.path("cache-target");
    let store = cache.join("selected");
    std::fs::create_dir(&cache).unwrap();
    std::fs::write(&store, b"preserved").unwrap();
    let paths = local_state_paths(&root.root);
    std::os::unix::fs::symlink(&cache, &paths.radio_cache).unwrap();
    std::os::unix::fs::symlink(&store, &paths.project).unwrap();
    let err = super::validate_local_state_paths(&paths).unwrap_err();
    assert!(err.to_string().contains("project and radio cache"));
    assert_eq!(std::fs::read(&store).unwrap(), b"preserved");
    std::fs::remove_file(store).unwrap();
    std::fs::remove_dir(cache).unwrap();
}

#[cfg(unix)]
#[test]
fn a_sidecar_and_an_existing_alias_are_one_entry_for_preflight() {
    let root = IsolatedStore::new("alias_sidecar");
    let paths = local_state_paths(&root.root);
    let candidate = super::lock_path_for(&paths.journal);
    std::fs::write(&candidate, b"profile fixture").unwrap();
    std::fs::hard_link(&candidate, &paths.project).unwrap();
    let err = paths.erase_journal().unwrap_err();
    assert!(err.to_string().contains("sidecars overlap"));
    assert_eq!(std::fs::read(&candidate).unwrap(), b"profile fixture");
}

#[test]
fn a_configured_store_inside_a_transaction_namespace_refuses_before_locking() {
    let root = IsolatedStore::new("reserved_names");
    let mut paths = local_state_paths(&root.root);
    std::fs::write(&paths.journal, b"retained").unwrap();
    let lock = super::lock_path_for(&paths.journal);
    let recovery = super::recovery_path_for(&lock);
    let temp = super::temp_path_for(&paths.journal);
    for other in [&temp, &lock, &recovery] {
        paths.project = other.clone();
        assert!(paths.erase_journal().is_err());
        assert!(erase_local_state(&paths, LocalStateEraseSelection::complete()).is_err());
        assert!(!lock.exists() && !recovery.exists() && !temp.exists());
        assert_eq!(std::fs::read(&paths.journal).unwrap(), b"retained");
    }
    paths.project = root.root.join("unrelated");
    paths.protected_radio_source = Some(temp.join("music"));
    assert!(paths.erase_journal().is_err());
    paths.protected_radio_source = None;
    paths.radio_cache = recovery.join("radio");
    assert!(paths.erase_journal().is_err());
    assert_eq!(std::fs::read(&paths.journal).unwrap(), b"retained");
}

#[test]
fn overlapping_managed_paths_fail_before_any_erasure() {
    let root = temp_file("overlapping_paths").with_extension("");
    let paths = LocalStatePaths {
        journey: root.join("journey.txt"),
        scores: root.join("radio").join("trance-001.wav"),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    };
    std::fs::create_dir_all(&paths.radio_cache).expect("fixture cache");
    std::fs::write(&paths.journey, b"plays 1\n").expect("journey fixture");
    std::fs::write(&paths.scores, b"score fixture").expect("overlap fixture");
    let error = erase_local_state(
        &paths,
        LocalStateEraseSelection {
            journey: true,
            scores: false,
            cairn: false,
            journal: false,
            project: false,
            preferences: false,
            radio_cache: true,
            crash_log: false,
        },
    )
    .expect_err("overlap must fail before deletion");
    assert_eq!(error.target(), "local-state path layout");
    assert!(
        paths.journey.exists(),
        "selected journey remains on failure"
    );
    assert!(paths.scores.exists(), "unselected score alias remains");
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn duplicate_file_store_paths_fail_before_any_erasure() {
    let root = temp_file("duplicate_paths").with_extension("");
    std::fs::create_dir_all(&root).expect("fixture root");
    let shared = root.join("shared.txt");
    std::fs::write(&shared, b"plays 1\n").expect("shared fixture");
    let paths = LocalStatePaths {
        journey: shared.clone(),
        scores: shared.clone(),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    };
    let error = erase_local_state(
        &paths,
        LocalStateEraseSelection {
            journey: true,
            scores: false,
            cairn: false,
            journal: false,
            project: false,
            preferences: false,
            radio_cache: false,
            crash_log: false,
        },
    )
    .expect_err("duplicate stores must fail before deletion");
    assert_eq!(error.target(), "local-state path layout");
    assert_eq!(
        std::fs::read(&shared).expect("shared state remains"),
        b"plays 1\n"
    );
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn unresolved_parent_alias_fails_before_lock_creation_or_erasure() {
    let root = temp_file("unresolved_parent_alias").with_extension("");
    std::fs::create_dir_all(&root).expect("fixture root");
    let shared = root.join("shared.txt");
    std::fs::write(&shared, b"50\tfixture\n").expect("shared fixture");
    let mut paths = local_state_paths(&root);
    paths.journey = root.join("missing").join("..").join("shared.txt");
    paths.scores = shared.clone();

    let error = erase_local_state(
        &paths,
        LocalStateEraseSelection {
            journey: true,
            scores: false,
            cairn: false,
            journal: false,
            project: false,
            preferences: false,
            radio_cache: false,
            crash_log: false,
        },
    )
    .expect_err("lexical alias must fail before acquiring a lock");

    assert_eq!(error.target(), "local-state path layout");
    assert!(error.to_string().contains("parent traversal"));
    assert_eq!(
        std::fs::read(&shared).expect("unselected score remains"),
        b"50\tfixture\n"
    );
    assert!(!root.join("missing").exists());
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[cfg(unix)]
#[test]
fn symlink_parent_traversal_cannot_bypass_file_or_radio_protection() {
    let base = temp_file("symlink_parent_alias").with_extension("");
    let root = base.join("root");
    let other = base.join("other");
    std::fs::create_dir_all(other.join("child")).expect("symlink target");
    std::fs::create_dir_all(&root).expect("fixture root");
    std::os::unix::fs::symlink(other.join("child"), root.join("link")).expect("directory symlink");
    let shared = other.join("shared.txt");
    std::fs::write(&shared, b"50\tfixture\n").expect("shared fixture");
    let mut paths = local_state_paths(&root);
    paths.journey = root.join("link").join("..").join("shared.txt");
    paths.scores = shared.clone();

    let file_error = erase_local_state(
        &paths,
        LocalStateEraseSelection {
            journey: true,
            scores: false,
            cairn: false,
            journal: false,
            project: false,
            preferences: false,
            radio_cache: false,
            crash_log: false,
        },
    )
    .expect_err("symlink traversal must fail before mutation");
    assert!(file_error.to_string().contains("parent traversal"));
    assert!(shared.exists());

    paths.journey = root.join("journey.txt");
    paths.scores = root.join("scores.txt");
    paths.radio_cache = other.join("radio");
    paths.protected_radio_source = Some(root.join("link").join(".."));
    std::fs::create_dir_all(&paths.radio_cache).expect("radio cache");
    let track = paths.radio_cache.join("trance-001.wav");
    std::fs::write(&track, b"RIFF protected").expect("radio fixture");

    let radio_error = erase_local_state(&paths, LocalStateEraseSelection::complete())
        .expect_err("symlink traversal must not hide protected overlap");
    assert!(radio_error.to_string().contains("parent traversal"));
    assert!(track.exists());
    std::fs::remove_dir_all(&base).expect("fixture cleanup");
}

#[cfg(windows)]
#[test]
fn missing_case_aliases_fail_before_lock_creation() {
    let root = temp_file("missing_case_aliases").with_extension("");
    std::fs::create_dir_all(&root).expect("fixture root");
    let mut paths = local_state_paths(&root);
    paths.journey = root.join("Journey.txt");
    paths.scores = root.join("journey.txt");

    let error = erase_local_state(&paths, LocalStateEraseSelection::complete())
        .expect_err("case-folded duplicate must fail before locking");

    assert_eq!(error.target(), "local-state path layout");
    assert!(error.to_string().contains("same path"));
    assert_eq!(
        std::fs::read_dir(&root)
            .expect("inspect untouched root")
            .count(),
        0
    );
    std::fs::remove_dir(&root).expect("fixture cleanup");
}

#[test]
fn selected_radio_source_overlap_blocks_complete_erasure() {
    let root = temp_file("protected_radio_overlap").with_extension("");
    let mut paths = local_state_paths(&root);
    paths.protected_radio_source = Some(paths.radio_cache.clone());
    std::fs::create_dir_all(&paths.radio_cache).expect("radio fixture");
    let track = paths.radio_cache.join("trance-001.wav");
    std::fs::write(&track, b"RIFF protected").expect("protected track");
    std::fs::write(&paths.journey, b"plays 1\n").expect("journey fixture");

    let error = erase_local_state(&paths, LocalStateEraseSelection::complete())
        .expect_err("selected soundtrack must not become an erasure target");

    assert_eq!(error.target(), "local-state path layout");
    assert!(error.to_string().contains("selected radio source"));
    assert_eq!(
        std::fs::read(&track).expect("protected track remains"),
        b"RIFF protected"
    );
    assert!(
        paths.journey.exists(),
        "other state remains before mutation"
    );

    paths.protected_radio_source = Some(root.clone());
    let ancestor_error = super::validate_local_state_paths(&paths)
        .expect_err("ancestor soundtrack path must also fail closed");
    assert!(ancestor_error.to_string().contains("selected radio source"));
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn complete_erasure_preflights_every_store_before_mutation() {
    let root = temp_file("complete_preflight").with_extension("");
    let paths = LocalStatePaths {
        journey: root.join("journey.txt"),
        scores: root.join("scores.txt"),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    };
    std::fs::create_dir_all(&paths.journey).expect("invalid Journey object");
    std::fs::write(&paths.scores, b"50\tfixture\n").expect("score fixture");
    std::fs::write(&paths.cairn, b"Ada\ttruth\n").expect("Cairn fixture");
    std::fs::write(&paths.journal, b"remembered experience\n").expect("journal fixture");
    persist_app_preferences_file(&paths.preferences, AppPreferences::default())
        .expect("preferences fixture");
    std::fs::create_dir(&paths.radio_cache).expect("cache fixture");
    std::fs::write(paths.radio_cache.join("trance-001.wav"), b"RIFF").expect("radio fixture");
    std::fs::write(&paths.crash_log, b"diagnostic").expect("crash fixture");

    let error = erase_local_state(&paths, LocalStateEraseSelection::complete())
        .expect_err("invalid Journey object blocks the transaction");
    assert_eq!(error.target(), "journey");
    assert!(paths.journey.is_dir());
    assert_eq!(
        std::fs::read(&paths.scores).expect("scores remain"),
        b"50\tfixture\n"
    );
    assert_eq!(
        std::fs::read(&paths.cairn).expect("Cairn remains"),
        b"Ada\ttruth\n"
    );
    assert_eq!(
        std::fs::read(&paths.journal).expect("journal remains"),
        b"remembered experience\n"
    );
    assert!(paths.preferences.is_file());
    assert!(paths.radio_cache.join("trance-001.wav").is_file());
    assert_eq!(
        std::fs::read(&paths.crash_log).expect("crash log remains"),
        b"diagnostic"
    );
    std::fs::remove_dir_all(&root).expect("fixture cleanup");
}

#[test]
fn cache_erasure_waits_for_the_shared_writer_lock() {
    let root = temp_file("cache_writer_lock").with_extension("");
    let paths = LocalStatePaths {
        journey: root.join("journey.txt"),
        scores: root.join("scores.txt"),
        cairn: root.join("cairn.txt"),
        journal: root.join("journal.txt"),
        project: root.join("project.txt"),
        preferences: root.join("preferences.txt"),
        radio_cache: root.join("radio"),
        protected_radio_source: None,
        crash_log: root.join("crash.log"),
    };
    std::fs::create_dir_all(&paths.radio_cache).expect("cache fixture");
    std::fs::write(paths.radio_cache.join("trance-001.wav"), b"RIFF").expect("track fixture");
    let guard = super::lock_local_state(&paths.radio_cache).expect("writer lock");
    let worker_paths = paths.clone();
    let (started_tx, started_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        started_tx.send(()).expect("signal start");
        let result = erase_local_state(
            &worker_paths,
            LocalStateEraseSelection {
                journey: false,
                scores: false,
                cairn: false,
                journal: false,
                project: false,
                preferences: false,
                radio_cache: true,
                crash_log: false,
            },
        );
        done_tx.send(result).expect("report erasure");
    });
    started_rx.recv().expect("worker started");
    assert!(
        done_rx.recv_timeout(Duration::from_millis(25)).is_err(),
        "erasure must wait while a writer owns the cache"
    );
    drop(guard);
    done_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("erasure resumes")
        .expect("cache erasure succeeds");
    worker.join().expect("worker joined");
    assert!(!paths.radio_cache.exists());
    std::fs::remove_dir(&root).expect("fixture cleanup");
}

fn exited_process_id() -> u32 {
    #[cfg(windows)]
    let mut child = Command::new("cmd")
        .args(["/C", "exit 0"])
        .spawn()
        .expect("spawn exited child");
    #[cfg(not(windows))]
    let mut child = Command::new("sh")
        .args(["-c", "true"])
        .spawn()
        .expect("spawn exited child");
    let pid = child.id();
    child.wait().expect("wait child");
    pid
}

#[test]
fn journey_deltas_merge_against_latest_file() {
    let path = temp_file("journey_merge");
    let base = Journey::default();
    let mut first = base.clone();
    first.visit("lorenz");
    first.consolidate("times-tables");
    first.play();
    persist_journey_delta(&path, &base, &first).expect("first write");

    let mut second = base.clone();
    second.visit("julia");
    second.win();
    let merged = persist_journey_delta(&path, &base, &second).expect("second write");

    assert!(merged.visited.contains("lorenz"));
    assert!(merged.visited.contains("julia"));
    assert!(merged.has_consolidated("times-tables"));
    assert_eq!(merged.plays, 1);
    assert_eq!(merged.wins, 1);
    assert_eq!(load_journey_file(&path), merged);
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn stale_journey_deltas_do_not_resurrect_forgotten_state() {
    let path = temp_file("journey_forget");
    let mut old = Journey::default();
    old.visit("lorenz");
    old.plays = 5;
    persist_journey_delta(&path, &Journey::default(), &old).expect("old write");
    remove_persisted_file(&path).expect("forget");

    let mut after = old.clone();
    after.visit("julia");
    after.play();
    let merged = persist_journey_delta(&path, &old, &after).expect("new delta");

    assert!(!merged.visited.contains("lorenz"));
    assert!(merged.visited.contains("julia"));
    assert_eq!(merged.plays, 1);
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn an_inaccessible_lock_entry_neither_grants_ownership_nor_runs_recovery() {
    use super::LockEntry;
    assert_eq!(
        LockEntry::from_lookup_error(io::ErrorKind::NotFound.into()).unwrap(),
        LockEntry::Missing
    );
    assert!(LockEntry::Missing.clear_or_recover(|| panic!("missing lock recovered")));
    assert!(!LockEntry::Busy.clear_or_recover(|| panic!("busy lock recovered")));
    assert!(LockEntry::Regular.clear_or_recover(|| true));
    assert!(!LockEntry::Regular.clear_or_recover(|| false));
    assert_eq!(
        LockEntry::from_lookup_error(io::ErrorKind::InvalidInput.into())
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidInput
    );
    let denied = LockEntry::from_lookup_error(io::ErrorKind::PermissionDenied.into());
    if cfg!(windows) {
        assert_eq!(denied.unwrap(), LockEntry::Busy);
        for code in [5, 32, 33, 303] {
            let error = io::Error::from_raw_os_error(code);
            assert!(super::should_retry_lock(&error));
            assert_eq!(
                LockEntry::from_lookup_error(error).unwrap(),
                LockEntry::Busy
            );
        }
    } else {
        assert_eq!(denied.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    }
}

#[test]
fn concurrent_journey_deltas_do_not_lose_updates() {
    let path = temp_file("journey_concurrent");
    let base = Journey::default();
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let path = path.clone();
            let base = base.clone();
            thread::spawn(move || {
                let mut after = base.clone();
                after.visit(&format!("room-{i}"));
                after.play();
                persist_journey_delta(&path, &base, &after).expect("persist delta");
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("thread joined");
    }

    let merged = load_journey_file(&path);
    assert_eq!(merged.visited.len(), 8);
    assert_eq!(merged.plays, 8);
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn score_records_merge_under_lock() {
    let path = temp_file("scores_merge");
    assert!(record_score_file(&path, "munch seed:1 board:0", 20).expect("write"));
    assert!(!record_score_file(&path, "munch seed:1 board:0", 10).expect("worse"));
    assert!(record_score_file(&path, "quiz seed:2 rounds:3", 2).expect("second key"));

    let board = load_scoreboard_file(&path);
    assert_eq!(board.entries["munch seed:1 board:0"], 20);
    assert_eq!(board.entries["quiz seed:2 rounds:3"], 2);
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn stale_lock_file_is_recovered_before_write() {
    let path = temp_file("stale_lock");
    let lock = super::lock_path_for(&path);
    let stale_started = super::current_unix_secs()
        .saturating_sub(super::LOCK_STALE_AFTER_SECS)
        .saturating_sub(1);
    std::fs::write(&lock, format!("started_unix_secs {stale_started}\n")).expect("stale lock");

    assert!(record_score_file(&path, "key", 1).expect("write after stale lock"));

    assert_eq!(load_scoreboard_file(&path).entries["key"], 1);
    assert!(!lock.exists());
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn dead_process_stale_lock_file_is_recovered_before_write() {
    let path = temp_file("dead_process_stale_lock");
    let lock = super::lock_path_for(&path);
    let stale_started = super::current_unix_secs()
        .saturating_sub(super::LOCK_STALE_AFTER_SECS)
        .saturating_sub(1);
    std::fs::write(
        &lock,
        format!(
            "pid {}\ntoken stale\nstarted_unix_secs {stale_started}\n",
            exited_process_id()
        ),
    )
    .expect("dead process stale lock");

    assert!(record_score_file(&path, "key", 1).expect("write after dead stale lock"));

    assert_eq!(load_scoreboard_file(&path).entries["key"], 1);
    assert!(!lock.exists());
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn recent_dead_process_lock_is_recovered_without_the_full_stale_wait() {
    let path = temp_file("recent_dead_lock");
    let lock = super::lock_path_for(&path);
    // A lock only seconds old, well under the 30-minute staleness window, but
    // held by a dead process, must recover after the short grace so a hard
    // crash does not block writers for half an hour.
    let recent_started = super::current_unix_secs()
        .saturating_sub(super::LOCK_DEAD_PID_GRACE_SECS)
        .saturating_sub(1);
    std::fs::write(
        &lock,
        format!(
            "pid {}\ntoken stale\nstarted_unix_secs {recent_started}\n",
            exited_process_id()
        ),
    )
    .expect("recent dead lock");

    assert!(record_score_file(&path, "key", 1).expect("write after recent dead lock"));
    assert_eq!(load_scoreboard_file(&path).entries["key"], 1);
    assert!(!lock.exists());
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn a_stale_daily_delta_does_not_move_the_streak_backward() {
    use crate::journey::Journey;
    // latest already recorded day 101 with a streak; a stale or out-of-order
    // delta carrying an earlier day must not regress last_daily or reset the
    // streak another writer already earned.
    let mut latest = Journey::default();
    let _ = latest.record_daily(100);
    let _ = latest.record_daily(101);
    let (day_before, streak_before) = (latest.last_daily, latest.streak);
    assert!(streak_before >= 2, "the setup earns a streak to protect");

    let before = Journey::default();
    let mut after = Journey::default();
    let _ = after.record_daily(100);

    super::merge_journey_delta(&before, &after, &mut latest);
    assert_eq!(latest.last_daily, day_before, "the day must not regress");
    assert_eq!(latest.streak, streak_before, "the streak must be preserved");
}

#[test]
fn a_new_daily_delta_advances_the_latest_streak() {
    let mut latest = Journey::default();
    let _ = latest.record_daily(100);
    let before = Journey::default();
    let mut after = Journey::default();
    let _ = after.record_daily(101);

    super::merge_journey_delta(&before, &after, &mut latest);

    assert_eq!(latest.last_daily, 101);
    assert_eq!(latest.streak, 2);
}

#[test]
fn a_seen_star_merges_forward_and_does_not_erase_one_already_recorded() {
    let mut latest = Journey::default();
    latest.seen.insert("lorenz".to_string());
    let before = Journey::default();
    let mut after = Journey::default();
    after.seen.insert("julia".to_string());
    super::merge_journey_delta(&before, &after, &mut latest);
    assert!(latest.seen.contains("lorenz"));
    assert!(latest.seen.contains("julia"));
}

#[test]
fn a_wager_merges_forward_and_does_not_erase_one_already_recorded() {
    let mut latest = Journey::default();
    assert!(latest.note_wager_token("attention:0:right"));
    let before = Journey::default();
    let mut after = Journey::default();
    assert!(after.note_wager_token("attention:1:wrong"));
    assert!(after.note_wager_token("strange-loop:2:right"));

    super::merge_journey_delta(&before, &after, &mut latest);

    assert!(latest.wagers.contains("attention:0:right"));
    assert!(latest.wagers.contains("attention:1:wrong"));
    assert!(latest.wagers.contains("strange-loop:2:right"));
    assert_eq!(latest.wagers.len(), 3);
}

#[test]
fn stale_recovery_marker_is_removed_before_acquire() {
    let path = temp_file("stale_recovery_marker");
    let lock = super::lock_path_for(&path);
    let marker = super::recovery_path_for(&lock);
    let stale_started = super::current_unix_secs()
        .saturating_sub(super::LOCK_STALE_AFTER_SECS)
        .saturating_sub(1);
    std::fs::write(&marker, format!("started_unix_secs {stale_started}\n"))
        .expect("stale recovery marker");

    assert!(record_score_file(&path, "key", 1).expect("write after stale marker"));

    assert_eq!(load_scoreboard_file(&path).entries["key"], 1);
    assert!(!marker.exists());
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn current_process_stale_lock_is_not_recovered() {
    let path = temp_file("current_process_lock");
    let lock = super::lock_path_for(&path);
    let stale_started = super::current_unix_secs()
        .saturating_sub(super::LOCK_STALE_AFTER_SECS)
        .saturating_sub(1);
    std::fs::write(
        &lock,
        format!(
            "pid {}\ntoken active\nstarted_unix_secs {stale_started}\n",
            std::process::id()
        ),
    )
    .expect("current process lock");

    assert!(!super::recover_stale_lock(&lock));
    assert!(lock.exists());

    std::fs::remove_file(lock).expect("cleanup lock");
}

#[test]
fn foreign_live_process_stale_lock_is_not_recovered() {
    let path = temp_file("foreign_process_lock");
    let lock = super::lock_path_for(&path);
    let mut child = LiveChild::spawn();
    let stale_started = super::current_unix_secs()
        .saturating_sub(super::LOCK_STALE_AFTER_SECS)
        .saturating_sub(1);
    std::fs::write(
        &lock,
        format!(
            "pid {}\ntoken active\nstarted_unix_secs {stale_started}\n",
            child.id()
        ),
    )
    .expect("foreign process lock");

    assert!(!super::recover_stale_lock(&lock));
    assert!(lock.exists());

    child.stop_and_wait();
    std::fs::remove_file(lock).expect("cleanup lock");
}

#[test]
fn lock_drop_does_not_remove_replacement_lock() {
    let path = temp_file("replacement_lock");
    let lock_path = super::lock_path_for(&path);
    let old_lock = super::PersistLock {
        path: lock_path.clone(),
        token: "old-token".to_string(),
        armed: true,
    };
    std::fs::write(&lock_path, "token replacement-token\n").expect("replacement lock");

    drop(old_lock);

    assert_eq!(
        std::fs::read_to_string(&lock_path).expect("replacement remains"),
        "token replacement-token\n"
    );
    std::fs::remove_file(lock_path).expect("cleanup replacement lock");
}

#[test]
fn lock_drop_does_not_read_unbounded_replacement_lock() {
    let path = temp_file("oversized_replacement_lock");
    let lock_path = super::lock_path_for(&path);
    let old_lock = super::PersistLock {
        path: lock_path.clone(),
        token: "old-token".to_string(),
        armed: true,
    };
    let file = std::fs::File::create(&lock_path).expect("oversized replacement lock");
    file.set_len(super::MAX_LOCK_FILE_BYTES + 1)
        .expect("make oversized lock");

    drop(old_lock);

    assert_eq!(
        std::fs::metadata(&lock_path)
            .expect("replacement metadata")
            .len(),
        super::MAX_LOCK_FILE_BYTES + 1
    );
    std::fs::remove_file(lock_path).expect("cleanup replacement lock");
}

#[test]
fn malformed_stale_lock_file_is_recovered_before_write() {
    let path = temp_file("malformed_stale_lock");
    let lock = super::lock_path_for(&path);
    let stale_started = super::current_unix_secs()
        .saturating_sub(super::LOCK_STALE_AFTER_SECS)
        .saturating_sub(1);
    let mut bytes = format!("started_unix_secs {stale_started}\npid\n").into_bytes();
    bytes.push(0xFF);
    std::fs::write(&lock, bytes).expect("malformed stale lock");

    assert!(record_score_file(&path, "key", 1).expect("write after malformed stale lock"));

    assert_eq!(load_scoreboard_file(&path).entries["key"], 1);
    assert!(!lock.exists());
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn concurrent_score_records_do_not_lose_keys() {
    let path = temp_file("scores_concurrent");
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let path = path.clone();
            thread::spawn(move || {
                record_score_file(&path, &format!("key:{i}"), i as i64).expect("record score");
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("thread joined");
    }

    let board = load_scoreboard_file(&path);
    assert_eq!(board.entries.len(), 8);
    assert_eq!(board.entries["key:7"], 7);
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn score_writer_waits_for_a_short_held_lock() {
    let path = temp_file("scores_waits_for_lock");
    let held_lock = super::PersistLock::acquire(&path).expect("hold lock");
    let writer_path = path.clone();
    let writer = thread::spawn(move || {
        record_score_file(&writer_path, "delayed", 1).expect("wait for lock");
    });

    thread::sleep(Duration::from_millis(700));
    drop(held_lock);
    writer.join().expect("writer joined");

    let board = load_scoreboard_file(&path);
    assert_eq!(board.entries["delayed"], 1);
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn atomic_replace_retries_without_hiding_the_destination() {
    let path = temp_file("atomic_replace_destination");
    let temp = temp_file("atomic_replace_source");
    std::fs::write(&path, b"old").expect("old destination");
    std::fs::write(&temp, b"new").expect("new temp");
    let mut attempts = 0;

    super::retry_atomic_replace_with(|| {
        assert_eq!(
            std::fs::read(&path).expect("destination remains readable"),
            b"old"
        );
        attempts += 1;
        if attempts < 3 {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "simulated transient sharing violation",
            ))
        } else {
            std::fs::rename(&temp, &path)
        }
    })
    .expect("atomic replace eventually succeeds");

    assert_eq!(attempts, 3);
    assert_eq!(std::fs::read(&path).expect("new destination"), b"new");
    assert!(!temp.exists());
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn atomic_replace_stops_immediately_on_a_nonretryable_error() {
    let mut attempts = 0;

    let error = super::retry_atomic_replace_with(|| {
        attempts += 1;
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "permanent replacement failure",
        ))
    })
    .expect_err("permanent errors must not retry");

    assert_eq!(attempts, 1);
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn atomic_replace_returns_the_last_error_after_the_retry_budget() {
    let mut attempts = 0;

    let error = super::retry_atomic_replace_with(|| {
        attempts += 1;
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("transient replacement failure {attempts}"),
        ))
    })
    .expect_err("retry budget must be finite");

    assert_eq!(attempts, 16);
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert!(error.to_string().ends_with("16"));
}

#[test]
fn atomic_replace_retry_admission_is_exact() {
    assert!(super::should_retry_atomic_replace(&io::Error::new(
        io::ErrorKind::AlreadyExists,
        "existing destination",
    )));
    assert!(super::should_retry_atomic_replace(&io::Error::new(
        io::ErrorKind::PermissionDenied,
        "sharing violation",
    )));
    assert!(!super::should_retry_atomic_replace(&io::Error::new(
        io::ErrorKind::InvalidData,
        "permanent error",
    )));
}

#[cfg(windows)]
#[test]
fn windows_sharing_retry_keeps_the_destination_readable() {
    use std::os::windows::fs::OpenOptionsExt;

    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;

    let path = temp_file("windows_sharing_destination");
    let temp = temp_file("windows_sharing_source");
    std::fs::write(&path, b"old").expect("old destination");
    std::fs::write(&temp, b"new").expect("new temp");
    let mut blocker = Some(
        std::fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .open(&path)
            .expect("open handle that denies replacement"),
    );

    let stop = Arc::new(AtomicBool::new(false));
    let missing = Arc::new(AtomicBool::new(false));
    let reads = Arc::new(AtomicUsize::new(0));
    let (ready_tx, ready_rx) = mpsc::channel();
    let reader_path = path.clone();
    let reader_stop = Arc::clone(&stop);
    let reader_missing = Arc::clone(&missing);
    let reader_reads = Arc::clone(&reads);
    let reader = thread::spawn(move || {
        let mut ready_tx = Some(ready_tx);
        while !reader_stop.load(Ordering::Relaxed) {
            match std::fs::read(&reader_path) {
                Ok(bytes) => {
                    assert!(bytes == b"old" || bytes == b"new");
                    reader_reads.fetch_add(1, Ordering::Relaxed);
                    if let Some(sender) = ready_tx.take() {
                        sender.send(()).expect("signal first read");
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    reader_missing.store(true, Ordering::Relaxed);
                }
                Err(error) => panic!("unexpected concurrent read error: {error}"),
            }
            thread::yield_now();
        }
    });
    ready_rx.recv().expect("reader observes old destination");
    let mut attempts = 0;

    super::retry_atomic_replace_with(|| {
        attempts += 1;
        let result = std::fs::rename(&temp, &path);
        if attempts == 1 {
            assert!(result.is_err(), "sharing handle must block first replace");
            drop(blocker.take());
        }
        result
    })
    .expect("replace after sharing handle closes");
    stop.store(true, Ordering::Relaxed);
    reader.join().expect("reader joined");

    assert!(attempts >= 2);
    assert!(reads.load(Ordering::Relaxed) > 0);
    assert!(!missing.load(Ordering::Relaxed));
    assert_eq!(std::fs::read(&path).expect("new destination"), b"new");
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn failed_precommit_write_removes_its_temp_file() {
    let path = temp_file("failed_write_destination");
    let temp = temp_file("failed_write_temp");
    std::fs::write(&path, b"old").expect("old destination");
    std::fs::write(&temp, b"partial").expect("temp placeholder");
    let read_only = File::open(&temp).expect("open temp without write access");

    let _error = super::write_and_commit(&path, &temp, read_only, b"new", || Ok(()))
        .expect_err("read-only temp must reject the write");

    assert_eq!(std::fs::read(&path).expect("old destination"), b"old");
    assert!(!temp.exists(), "failed temp must not become an orphan");
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn postcommit_sync_failure_does_not_turn_a_committed_delta_into_an_error() {
    let path = temp_file("postcommit_sync_destination");
    let temp = temp_file("postcommit_sync_temp");
    let base = Journey::default();
    let mut first = base.clone();
    first.play();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .expect("create temp");

    super::write_and_commit(&path, &temp, file, first.to_text().as_bytes(), || {
        Err(io::Error::other("simulated postcommit sync failure"))
    })
    .expect("the visible commit remains successful");

    let mut second = first.clone();
    second.play();
    let merged = persist_journey_delta(&path, &first, &second).expect("next delta");
    assert_eq!(merged.plays, 2, "the committed first delta is not replayed");
    remove_persisted_file(&path).expect("cleanup");
}

#[cfg(unix)]
#[test]
fn test_filesystem_accepts_parent_directory_sync() {
    let path = temp_file("parent_sync_support");
    std::fs::write(&path, b"state").expect("state file");
    super::open_parent_directory(&path)
        .expect("open parent directory")
        .sync_all()
        .expect("sync parent directory");
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn pending_lock_drop_removes_the_owned_error_path_lock() {
    let path = temp_file("pending_lock_cleanup");
    let lock = super::lock_path_for(&path);
    let token = "pending-token".to_string();
    std::fs::write(&lock, format!("token {token}\n")).expect("pending lock");

    drop(super::PendingPersistLock::new(lock.clone(), token));

    assert!(!lock.exists());
}

#[test]
fn oversized_journey_file_loads_as_default_but_write_preserves_file() {
    let path = temp_file("journey_oversized");
    let file = std::fs::File::create(&path).expect("oversized placeholder");
    file.set_len(super::MAX_JOURNEY_FILE_BYTES + 1)
        .expect("make sparse oversized journey");

    assert_eq!(load_journey_file(&path), Journey::default());

    let base = Journey::default();
    let mut after = Journey::default();
    after.play();
    let error =
        persist_journey_delta(&path, &base, &after).expect_err("oversized is not overwritten");

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        std::fs::metadata(&path).expect("metadata").len(),
        super::MAX_JOURNEY_FILE_BYTES + 1
    );
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn journal_record_rejects_a_result_over_the_read_limit_without_mutation() {
    let path = temp_file("journal_growth_limit");
    let text = "x".repeat(1_000);
    let line = format!("1\tkind\tsubject\t{text}\t\n");
    let count = super::MAX_JOURNAL_FILE_BYTES as usize / line.len();
    let original = line.repeat(count);
    assert!(original.len() as u64 <= super::MAX_JOURNAL_FILE_BYTES);
    std::fs::write(&path, &original).expect("journal fixture");

    let error = record_journal_file(
        &path,
        crate::JournalRecord {
            recorded_at_utc: 1,
            event_at_utc: 1,
            source: crate::JOURNAL_SOURCE_SELF_AUTHORED,
            kind: "kind",
            subject: "subject",
            text: &text,
            affect: None,
        },
    )
    .expect_err("growth past the readable limit must fail");

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        std::fs::read(&path).expect("preserved journal"),
        original.as_bytes()
    );
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn project_file_is_an_explicit_chain_and_erasure_leaves_the_journal() {
    let store = IsolatedStore::new("project_store");
    let project = store.path("project.txt");
    let journal = store.path("journal.txt");
    let hostile = store.path("hostile.txt");
    let malformed = store.path("malformed.txt");
    let oversized = store.path("oversized.txt");

    let draft = crate::ProjectDraft {
        recorded_at_utc: 30,
        question: "What period do these two oscillators share?".to_string(),
        next: crate::ProjectNext::StudyRoom {
            room: "kepler-areas".to_string(),
        },
        rooms: vec!["kepler-areas".to_string()],
        evidence: Vec::new(),
        creation: None,
    };
    assert!(
        try_load_project_file(&project)
            .expect("missing is empty")
            .is_empty()
    );
    let stored = keep_project_file(&project, &draft).expect("keep");
    assert!(matches!(
        stored,
        crate::ProjectStore::Appended { revision_id: 1, .. }
    ));
    let bytes = std::fs::read(&project).expect("project bytes");
    let again = keep_project_file(&project, &draft).expect("same payload");
    assert!(matches!(
        again,
        crate::ProjectStore::AlreadyPresent { revision_id: 1, .. }
    ));
    assert_eq!(std::fs::read(&project).expect("unchanged"), bytes);
    assert!(!super::lock_path_for(&project).exists());
    assert_eq!(
        try_load_project_file(&project)
            .expect("load")
            .revision(1)
            .expect("row")
            .rooms(),
        &["kepler-laws".to_string()]
    );

    let mut other = crate::ProjectChain::new();
    let mut different = draft.clone();
    different.question = "A second question that still needs confirm.".to_string();
    other.keep(&different).expect("other");
    let held = import_project_file(
        &project,
        &other.revision(1).expect("row").to_document(),
        40,
        None,
        false,
    )
    .expect("hold");
    assert_eq!(held, crate::ProjectStore::NeedsConfirm);
    assert_eq!(
        std::fs::read(&project).expect("import wrote nothing"),
        bytes
    );

    record_journal_file(
        &journal,
        crate::JournalRecord {
            recorded_at_utc: 8,
            event_at_utc: 7,
            source: crate::JOURNAL_SOURCE_SELF_AUTHORED,
            kind: "encounter",
            subject: "lissajous",
            text: "journal-stays",
            affect: None,
        },
    )
    .expect("journal");
    let journal_bytes = std::fs::read(&journal).expect("journal bytes");
    erase_project_file(&project).expect("erase project");
    assert!(!project.exists());
    assert!(!super::lock_path_for(&project).exists());
    assert_eq!(
        std::fs::read(&journal).expect("journal survives"),
        journal_bytes
    );

    keep_project_file(&project, &draft).expect("restore project");
    erase_journal_file(&journal).expect("erase journal");
    assert!(!journal.exists());
    assert!(
        try_load_project_file(&project)
            .expect("project survives")
            .revision(1)
            .is_some()
    );

    let mut bad = draft.clone();
    bad.creation = Some("../secret.num".to_string());
    assert!(keep_project_file(&hostile, &bad).is_err());
    assert!(!hostile.exists());

    std::fs::write(&malformed, b"not a chain\n").expect("malformed");
    assert!(try_load_project_file(&malformed).is_err());
    assert!(keep_project_file(&malformed, &draft).is_err());
    assert_eq!(
        std::fs::read(&malformed).expect("preserved"),
        b"not a chain\n"
    );

    let file = std::fs::File::create(&oversized).expect("create oversized");
    file.set_len(crate::MAX_PROJECT_FILE_BYTES + 1)
        .expect("size");
    drop(file);
    let error = try_load_project_file(&oversized).expect_err("oversized");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(keep_project_file(&oversized, &draft).is_err());
    assert_eq!(
        std::fs::metadata(&oversized).expect("metadata").len(),
        crate::MAX_PROJECT_FILE_BYTES + 1
    );
}

#[test]
fn route_project_file_roundtrip_and_failed_changes_preserve_committed_bytes() {
    let store = IsolatedStore::new("route_project_store");
    let path = store.path("project.txt");
    let creation = crate::RouteCreation::new(
        crate::route_workbench::RouteWorkbench::first_town()
            .town()
            .clone(),
    )
    .unwrap();
    let mut draft = crate::ProjectDraft {
        recorded_at_utc: 30,
        question: "Which street changes the best round trip?".into(),
        next: crate::ProjectNext::OpenRoute {
            capsule: creation.to_capsule(),
        },
        rooms: vec!["route-lab".into()],
        evidence: Vec::new(),
        creation: Some(creation.to_capsule()),
    };
    keep_project_file(&path, &draft).unwrap();
    let before = std::fs::read(&path).unwrap();
    let chain = try_load_project_file(&path).unwrap();
    assert_eq!(
        chain.revision(1).unwrap().creation_capsule(),
        Some(creation.to_capsule().as_str())
    );
    let document = chain.revision(1).unwrap().to_document();
    let other = store.path("other.txt");
    import_project_file(&other, &document, 31, None, true).unwrap();
    assert_eq!(
        try_load_project_file(&other)
            .unwrap()
            .revision(1)
            .unwrap()
            .identity_hex(),
        chain.revision(1).unwrap().identity_hex()
    );
    draft.creation = Some(
        creation
            .to_capsule()
            .replace("road 1 3 3 open", "road 1 3 6 open"),
    );
    assert!(keep_project_file(&path, &draft).is_err());
    assert!(super::correct_project_file(&path, 1, &draft).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!super::lock_path_for(&path).exists());
    assert_eq!(super::inspect_managed_file(&path).unwrap().sidecar_files, 0);
}

#[test]
fn journal_erase_propagates_non_missing_removal_errors() {
    let path = temp_file("journal_erase_directory");
    std::fs::create_dir(&path).expect("directory fixture");

    assert!(erase_journal_file(&path).is_err());
    assert!(path.is_dir(), "failed erase must preserve the object");
    std::fs::remove_dir(&path).expect("cleanup");
}

#[test]
fn oversized_score_file_loads_as_default_but_write_preserves_file() {
    let path = temp_file("scores_oversized");
    let file = std::fs::File::create(&path).expect("oversized placeholder");
    file.set_len(super::MAX_SCOREBOARD_FILE_BYTES + 1)
        .expect("make sparse oversized scoreboard");

    assert_eq!(load_scoreboard_file(&path), Scoreboard::default());
    let error =
        record_score_file(&path, "munch seed:1 board:0", 20).expect_err("oversized preserved");

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        std::fs::metadata(&path).expect("metadata").len(),
        super::MAX_SCOREBOARD_FILE_BYTES + 1
    );
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn invalid_utf8_persistence_file_is_not_overwritten_from_default() {
    let path = temp_file("journey_invalid_utf8");
    std::fs::write(&path, b"plays=9\nvisited=lorenz\n\xFF").expect("invalid utf8");
    let base = Journey::default();
    let mut after = Journey::default();
    after.play();

    let error = persist_journey_delta(&path, &base, &after).expect_err("invalid utf8 blocks write");

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        std::fs::read(&path).expect("original bytes"),
        b"plays=9\nvisited=lorenz\n\xFF"
    );
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn invalid_utf8_score_file_is_not_overwritten_from_default() {
    let path = temp_file("score_invalid_utf8");
    std::fs::write(&path, b"key\t9\n\xFF").expect("invalid utf8 score");

    let error = record_score_file(&path, "munch seed:1 board:0", 20)
        .expect_err("invalid utf8 blocks score write");

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        std::fs::read(&path).expect("original bytes"),
        b"key\t9\n\xFF"
    );
    remove_persisted_file(&path).expect("cleanup");
}

#[test]
fn remove_persisted_file_is_idempotent() {
    let path = temp_file("remove");
    record_score_file(&path, "key", 1).expect("write score");
    assert_ne!(load_scoreboard_file(&path), Scoreboard::default());
    remove_persisted_file(&path).expect("first remove");
    remove_persisted_file(&path).expect("second remove");
    assert_eq!(load_scoreboard_file(&path), Scoreboard::default());
}

#[test]
fn release_operations_migration_and_rollback_drill() {
    let root = temp_file("migration_rollback_drill");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("drill dir");

    // 1. Legacy v1 preferences migrate forward cleanly while preserving player choices.
    let prefs_path = root.join("preferences.txt");
    let v1_prefs = "NUMINOUS_PREFERENCES 1\nvolume_percent 45\nmuted true\nera phosphor\nwindow_mode windowed\n";
    std::fs::write(&prefs_path, v1_prefs).expect("write v1 prefs");
    let loaded = read_app_preferences_file(&prefs_path).expect("v1 prefs load cleanly");
    assert_eq!(loaded.era, Era::Phosphor);
    assert!(loaded.muted);
    assert_eq!(loaded.music_volume_percent, 100);

    // 2. A newer persisted preferences file written cleanly survives round-trip,
    //    and an unsupported future schema version fails closed without erasing on-disk bytes.
    let upgraded = AppPreferences {
        era: Era::Modern,
        window_mode: WindowModePreference::Borderless,
        ..AppPreferences::default()
    };
    persist_app_preferences_file(&prefs_path, upgraded).expect("persist upgraded prefs");
    let roundtrip = read_app_preferences_file(&prefs_path).expect("upgraded prefs load");
    assert_eq!(roundtrip.era, Era::Modern);
    assert_eq!(roundtrip.window_mode, WindowModePreference::Borderless);

    let future_bytes = b"NUMINOUS_PREFERENCES 999\nvolume_percent 45\n";
    std::fs::write(&prefs_path, future_bytes).expect("write future prefs");
    let error = read_app_preferences_snapshot(&prefs_path)
        .expect_err("future schema version must fail closed");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        std::fs::read(&prefs_path).expect("future bytes intact"),
        future_bytes,
        "failed migration read must not overwrite player file"
    );

    // 3. Journey and scoreboard delta saves preserve existing state on reload.
    let journey_path = root.join("journey.txt");
    let before = Journey::default();
    let mut after = Journey::default();
    after.visit("times-tables");
    after.play();
    persist_journey_delta(&journey_path, &before, &after).expect("save journey");
    let saved_journey = load_journey_file(&journey_path);
    assert_eq!(saved_journey.plays, 1);
    assert!(saved_journey.visited.contains("times-tables"));

    let scores_path = root.join("scores.txt");
    record_score_file(&scores_path, "munch seed:7 board:0", 42).expect("save score");
    let saved_scores = load_scoreboard_file(&scores_path);
    assert_eq!(saved_scores.entries.get("munch seed:7 board:0"), Some(&42));

    // 4. Legacy v1 Studio capsule parses cleanly and future capsule version fails closed.
    let legacy_v1 = "NUMINOUS_STUDIO 1\nexpr=sin(x)\nxmin=-6.283185\nxmax=6.283185\na=1\n";
    let reopened_v1 =
        crate::StudioCreation::from_num_file(legacy_v1).expect("v1 capsule opens cleanly");
    assert_eq!(reopened_v1.source(), "sin(x)");
    let future_capsule = "NUMINOUS_STUDIO 99\nexpr=sin(x)\nxmin=-6.283185\nxmax=6.283185\na=1\n";
    let future_err = crate::StudioCreation::from_num_file(future_capsule)
        .expect_err("future capsule fails closed");
    assert!(future_err.contains("newer Numinous"), "{future_err}");

    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn open_private_append_rejects_symlink_at_kernel_level() {
    use std::os::unix::fs::symlink;
    let root = temp_file("open_private_append_symlink");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    let target = root.join("target.log");
    std::fs::write(&target, b"original\n").expect("write target");
    let link = root.join("link.log");
    symlink(&target, &link).expect("create symlink");
    let err = super::open_private_append(&link).expect_err("O_NOFOLLOW must reject symlink");
    assert_eq!(
        err.kind(),
        io::ErrorKind::InvalidData,
        "kernel O_NOFOLLOW must map ELOOP via symlink_state_error (InvalidData), got {err:?}"
    );
    assert!(
        err.to_string().contains("symlink"),
        "error should identify symlink refusal, got {err}"
    );
    assert_eq!(
        std::fs::read(&target).expect("target intact"),
        b"original\n"
    );
    let _ = std::fs::remove_dir_all(&root);
}
