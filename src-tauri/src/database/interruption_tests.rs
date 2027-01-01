//! Interrupted operations and damaged storage.
//!
//! The fault tests terminate a child process at a named durable boundary and then reopen the same
//! installation. They prove PROCESS-level recovery only: the operating system still holds written
//! data after the exit. They are NOT evidence about physical power loss or hardware caches.

use super::*;
use std::collections::BTreeMap;

const COLD_JOURNAL: &[u8] = &[0; 512];

struct Installation {
    root: tempfile::TempDir,
}

impl Installation {
    fn new() -> Self {
        let installation = Self {
            root: tempfile::tempdir().unwrap(),
        };
        fs::create_dir(installation.directory()).unwrap();
        fs::create_dir(installation.archives()).unwrap();
        installation
    }
    fn root(&self) -> PathBuf {
        self.root.path().canonicalize().unwrap()
    }
    fn directory(&self) -> PathBuf {
        self.root().join("database")
    }
    fn archives(&self) -> PathBuf {
        self.root().join("archives")
    }
    fn preserved(&self) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(self.root().join("backups")) else {
            return Vec::new();
        };
        entries
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("preserved-unreadable-")
            })
            .collect()
    }
    fn open(&self) -> Database {
        Database::acquire(&self.directory()).unwrap()
    }
}

impl Drop for Installation {
    fn drop(&mut self) {
        let mut directories = self.preserved();
        directories.push(self.directory());
        for directory in directories {
            keys::remove(&directory);
            keys::remove(&directory.join("restore.pending"));
        }
    }
}

/// A synthetic installation with a Backup taken before a later audit event.
struct Fixture {
    installation: Installation,
    archive: PathBuf,
    identity: Zeroizing<String>,
    database_id: String,
    /// A genuine write-ahead log of the old database, holding committed frames.
    old_wal: Vec<u8>,
}

fn fixture() -> Fixture {
    let installation = Installation::new();
    let mut db = installation.open();
    db.initialize().unwrap();
    let identity = db.recovery_key().unwrap();
    db.confirm(true).unwrap();
    let Status::Ready { database_id, .. } = db.status() else {
        panic!("expected ready database");
    };
    audit(
        db.connection.as_ref().unwrap(),
        "snapshot_marker",
        "success",
    )
    .unwrap();
    let archive = db
        .create_manual_backup(Some(&installation.archives()), |_| {})
        .unwrap()
        .path;
    audit(db.connection.as_ref().unwrap(), "later_marker", "success").unwrap();
    let old_wal = fs::read(installation.directory().join("protected.db-wal")).unwrap();
    assert!(!old_wal.is_empty());
    drop(db);
    Fixture {
        installation,
        archive,
        identity,
        database_id,
        old_wal,
    }
}

#[derive(Clone, Copy, Debug)]
enum Damage {
    MissingDatabase,
    TruncatedDatabase,
    CorruptedDatabase,
    MissingKey,
    MismatchedKey,
    UnresolvedEarlierRestore,
}

fn damage(fixture: &Fixture, damage: Damage) {
    let directory = fixture.installation.directory();
    let database = directory.join(DATABASE);
    match damage {
        Damage::MissingDatabase => fs::remove_file(&database).unwrap(),
        Damage::TruncatedDatabase => {
            let bytes = fs::read(&database).unwrap();
            fs::write(&database, &bytes[..1000]).unwrap();
        }
        Damage::CorruptedDatabase => {
            let mut bytes = fs::read(&database).unwrap();
            bytes[100..200].fill(0x5a);
            fs::write(&database, bytes).unwrap();
        }
        Damage::MissingKey => keys::remove(&directory),
        Damage::MismatchedKey => keys::replace(&directory, &random_key().unwrap()).unwrap(),
        Damage::UnresolvedEarlierRestore => {
            keys::remove(&directory);
            fs::create_dir(directory.join("restore.pending")).unwrap();
            fs::write(directory.join("restore.pending/leftover"), b"leftover").unwrap();
        }
    }
    fs::write(directory.join("protected.db-wal"), &fixture.old_wal).unwrap();
    fs::write(directory.join("protected.db-shm"), [7; 32_768]).unwrap();
    fs::write(directory.join("protected.db-journal"), COLD_JOURNAL).unwrap();
    fs::write(directory.join("initializing.db-journal"), b"stale stage").unwrap();
}

/// Neither holds shop data: the ownership lock, and the log every failed open appends to.
const UNCOMPARED: [&str; 2] = ["owner.lock", DIAGNOSTICS_FILE];

/// Every file below the installation directory, except `UNCOMPARED`.
fn files(directory: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut result = BTreeMap::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            for (inner, bytes) in files(&path) {
                result.insert(format!("{name}/{inner}"), bytes);
            }
        } else if !UNCOMPARED.contains(&name.as_str()) {
            result.insert(name, fs::read(path).unwrap());
        }
    }
    result
}

fn restore(
    fixture: &Fixture,
    db: &mut Database,
    confirmed: bool,
    target: Option<&Path>,
) -> Result<Status> {
    db.restore_backup(
        &fixture.archive,
        fixture.identity.clone(),
        confirmed,
        target,
    )
}

fn assert_restored(fixture: &Fixture) {
    assert_restored_state(
        &fixture.installation.directory(),
        &fixture.database_id,
        &fixture.identity,
    );
}

fn assert_restored_state(directory: &Path, expected_id: &str, identity: &str) {
    let mut db = Database::acquire(directory).unwrap();
    assert!(matches!(db.status(), Status::Ready { database_id, .. } if database_id == expected_id));
    let operations: String = db
        .connection
        .as_ref()
        .unwrap()
        .query_row(
            "SELECT group_concat(operation || ':' || outcome) FROM audit_events",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(operations.contains("snapshot_marker:success"));
    assert!(operations.contains("restore:success"));
    assert!(!operations.contains("later_marker"));
    assert!(!operations.contains(identity));
    assert!(!directory.join("restore.pending").exists());
    assert!(!directory.join("restore.retired").exists());
    assert!(!directory.join("protected.db-journal").exists());
    assert!(!directory.join("initializing.db-journal").exists());
}

#[test]
fn exceptional_restore_preserves_unreadable_data_before_replacing_it() {
    for case in [
        Damage::MissingDatabase,
        Damage::TruncatedDatabase,
        Damage::CorruptedDatabase,
        Damage::MissingKey,
        Damage::MismatchedKey,
        Damage::UnresolvedEarlierRestore,
    ] {
        let fixture = fixture();
        let directory = fixture.installation.directory();
        damage(&fixture, case);
        let mut db = fixture.installation.open();
        assert!(
            matches!(db.status(), Status::RecoveryRequired { .. }),
            "{case:?}"
        );
        // Baseline after SQLite's own read of the damaged state.
        let before = files(&directory);
        let old_key = keys::load(&directory).ok();

        assert!(
            matches!(
                restore(&fixture, &mut db, false, None),
                Err(Failure::RestoreConfirmationRequired)
            ),
            "{case:?}"
        );
        assert!(files(&directory) == before, "unconfirmed changed {case:?}");
        assert!(fixture.installation.preserved().is_empty());

        let status = restore(&fixture, &mut db, true, None);
        assert!(matches!(status, Ok(Status::Ready { .. })), "{case:?}");
        drop(db);

        let preserved = fixture.installation.preserved();
        assert_eq!(preserved.len(), 1, "{case:?}");
        let copies = files(&preserved[0]);
        for (name, bytes) in &before {
            if name != "protected.db-shm" {
                assert!(copies.get(name) == Some(bytes), "{case:?}: {name} differs");
            }
        }
        assert!(
            keys::load(&preserved[0]).ok().map(|key| *key) == old_key.map(|key| *key),
            "{case:?}: key association"
        );
        assert_restored(&fixture);
        let db = fixture.installation.open();
        drop(db);
    }
}

#[test]
fn exceptional_restore_rejects_invalid_archives_without_touching_anything() {
    let fixture = fixture();
    let directory = fixture.installation.directory();
    damage(&fixture, Damage::TruncatedDatabase);
    let bytes = fs::read(&fixture.archive).unwrap();
    let mut tampered = bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    let invalid = [
        ("garbage.age", b"not an archive".to_vec()),
        ("truncated.age", bytes[..bytes.len() - 100].to_vec()),
        ("tampered.age", tampered),
    ];
    let (other_key, _) = recovery::generate().unwrap();
    let other_key = Zeroizing::new(std::str::from_utf8(&other_key).unwrap().to_owned());
    let mut db = fixture.installation.open();
    assert!(matches!(db.status(), Status::RecoveryRequired { .. }));
    let before = files(&directory);
    for (name, contents) in invalid {
        let path = fixture.installation.archives().join(name);
        fs::write(&path, contents).unwrap();
        assert!(matches!(
            db.restore_backup(&path, fixture.identity.clone(), true, None),
            Err(Failure::BackupVerificationFailed)
        ));
    }
    assert!(matches!(
        db.restore_backup(&fixture.archive, other_key, true, None),
        Err(Failure::BackupVerificationFailed)
    ));
    assert!(files(&directory) == before);
    assert!(fs::read_dir(&directory)
        .unwrap()
        .all(|entry| !entry.unwrap().path().is_dir()));
    assert!(fixture.installation.preserved().is_empty());
}

fn assert_preservation_blocked(
    fixture: &Fixture,
    db: &mut Database,
    target: Option<&Path>,
    expected: Failure,
) {
    let directory = fixture.installation.directory();
    let before = files_without_following(&directory);
    let key = keys::load(&directory).unwrap();
    assert_eq!(restore(fixture, db, true, target).err(), Some(expected));
    assert!(files_without_following(&directory) == before);
    assert!(*keys::load(&directory).unwrap() == *key);
    assert!(!directory.join("restore.pending").exists());
    assert!(fixture.installation.preserved().is_empty());
}

/// Like `files`, tolerating the deliberately unreadable or non-regular entries.
fn files_without_following(directory: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read(&path).ok(),
            )
        })
        .filter(|(name, _)| !UNCOMPARED.contains(&name.as_str()))
        .collect()
}

#[test]
fn exceptional_restore_aborts_when_preservation_cannot_complete() {
    let fixture = fixture();
    let directory = fixture.installation.directory();
    damage(&fixture, Damage::TruncatedDatabase);
    let mut db = fixture.installation.open();
    assert!(matches!(db.status(), Status::RecoveryRequired { .. }));

    let regular_file = fixture.installation.root().join("not-a-directory");
    fs::write(&regular_file, b"x").unwrap();
    for target in [
        fixture.installation.root().join("missing"),
        regular_file,
        directory.clone(),
    ] {
        assert_preservation_blocked(
            &fixture,
            &mut db,
            Some(&target),
            Failure::RestorePreservationUnavailable,
        );
    }

    // A non-regular sidecar cannot be copied faithfully, so nothing may be replaced.
    let journal = directory.join("protected.db-journal");
    fs::remove_file(&journal).unwrap();
    fs::create_dir(&journal).unwrap();
    assert_preservation_blocked(&fixture, &mut db, None, Failure::RestorePreservationFailed);
    fs::remove_dir(&journal).unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::{symlink, PermissionsExt};
        symlink(directory.join(DATABASE), &journal).unwrap();
        assert_preservation_blocked(&fixture, &mut db, None, Failure::RestorePreservationFailed);
        fs::remove_file(&journal).unwrap();

        let mode = |path: &Path, mode| {
            fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
        };
        let shm = directory.join("protected.db-shm");
        mode(&shm, 0o000);
        assert_preservation_blocked(&fixture, &mut db, None, Failure::RestorePreservationFailed);
        mode(&shm, 0o600);

        let read_only = fixture.installation.root().join("read-only");
        fs::create_dir(&read_only).unwrap();
        mode(&read_only, 0o500);
        assert_preservation_blocked(
            &fixture,
            &mut db,
            Some(&read_only),
            Failure::RestorePreservationUnavailable,
        );
        mode(&read_only, 0o700);
    }

    assert!(matches!(
        restore(&fixture, &mut db, true, None),
        Ok(Status::Ready { .. })
    ));
}

const FAULT_DIRECTORY: &str = "DUKKANA_TEST_FAULT_DIRECTORY";

fn upgrade_plan_objects() -> [migrations::SchemaObject; 5] {
    [
        migrations::SCHEMA_OBJECTS[0],
        migrations::SCHEMA_OBJECTS[1],
        migrations::SCHEMA_OBJECTS[2],
        migrations::SCHEMA_OBJECTS[3],
        (
            "added_step",
            "table",
            "CREATE TABLE added_step (id INTEGER PRIMARY KEY)",
        ),
    ]
}

fn upgrade(db: &mut Database, safety_target: &Path) -> Result<()> {
    let steps = [
        migrations::V1_SCHEMA_SQL,
        "CREATE TABLE added_step (id INTEGER PRIMARY KEY)",
    ];
    let objects = upgrade_plan_objects();
    let plan = migrations::MigrationPlan {
        target_version: 2,
        min_supported_version: 1,
        steps: &steps,
        objects: &objects,
        audit_objects: &migrations::SCHEMA_OBJECTS[1..],
    };
    db.open_with_key_store_and_plan(keys::load, &plan, Some(safety_target))
}

#[test]
#[ignore = "invoked only by the process fault tests"]
fn fault_probe() {
    let directory = PathBuf::from(std::env::var_os(FAULT_DIRECTORY).unwrap());
    let mut db = Database::acquire(&directory).unwrap();
    match std::env::var("DUKKANA_TEST_OPERATION").unwrap().as_str() {
        "initialize" => db.initialize().unwrap(),
        "upgrade" => {
            let safety = PathBuf::from(std::env::var_os("DUKKANA_TEST_TARGET").unwrap());
            upgrade(&mut db, &safety).unwrap();
        }
        "restore" => {
            let archive = PathBuf::from(std::env::var_os("DUKKANA_TEST_ARCHIVE").unwrap());
            // A synthetic key belonging to a throwaway test installation.
            let identity = Zeroizing::new(std::env::var("DUKKANA_TEST_IDENTITY").unwrap());
            db.restore_backup(&archive, identity, true, None).unwrap();
        }
        "verify-restored" => {
            drop(db);
            let var = |name| std::env::var(name).unwrap();
            assert_restored_state(
                &directory,
                &var("DUKKANA_TEST_DATABASE_ID"),
                &var("DUKKANA_TEST_IDENTITY"),
            );
            let operating = keys::load(&directory).unwrap();
            assert_ne!(hex(operating.as_slice()), var("DUKKANA_TEST_OLD_KEY"));
            assert!(matches!(
                keys::load(&directory.join("restore.pending")),
                Err(Failure::KeyMissing)
            ));
            // This process repaired the item, so it also removes it.
            keys::remove(&directory);
        }
        operation => panic!("unknown operation {operation}"),
    }
}

fn probe(
    directory: &Path,
    operation: &str,
    fault: &str,
    extra: &[(&str, &std::ffi::OsStr)],
) -> Option<i32> {
    std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "database::interruption_tests::fault_probe",
        ])
        .env(FAULT_DIRECTORY, directory)
        .env("DUKKANA_TEST_OPERATION", operation)
        .env("DUKKANA_TEST_FAULT", fault)
        .envs(extra.iter().copied())
        .status()
        .unwrap()
        .code()
}

/// Runs an operation in a child process which exits at `fault` without running destructors.
fn interrupt(directory: &Path, operation: &str, fault: &str, extra: &[(&str, &std::ffi::OsStr)]) {
    let code = probe(directory, operation, fault, extra);
    assert_eq!(code, Some(86), "boundary {fault} was not reached");
}

#[test]
fn interrupted_initialization_resumes_without_plaintext_or_partial_readiness() {
    for fault in [
        "init_before_key",
        "init_after_key",
        "init_before_publish",
        "init_after_publish",
    ] {
        let installation = Installation::new();
        interrupt(&installation.directory(), "initialize", fault, &[]);
        let mut db = installation.open();
        assert!(
            matches!(db.status(), Status::ConfirmationRequired),
            "{fault}"
        );
        assert!(!fs::read(installation.directory().join(DATABASE))
            .unwrap()
            .starts_with(b"SQLite format 3\0"));
        assert!(!installation.directory().join(STAGING).exists());
        db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        assert!(matches!(db.status(), Status::Ready { .. }), "{fault}");
    }
}

#[test]
fn interrupted_migration_leaves_a_coherent_version_and_a_safety_backup() {
    for (fault, version) in [
        ("migration_before_commit", 1),
        ("migration_after_commit", 2),
    ] {
        let fixture = fixture();
        let directory = fixture.installation.directory();
        let safety = fixture.installation.root().join("safety");
        fs::create_dir(&safety).unwrap();
        let key = keys::load(&directory).unwrap();
        interrupt(
            &directory,
            "upgrade",
            fault,
            &[("DUKKANA_TEST_TARGET", safety.as_os_str())],
        );

        let archives: Vec<_> = fs::read_dir(&safety)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(archives.len(), 1);
        let verified = backup::verify_archive_file(
            &archives[0],
            fixture.identity.as_bytes(),
            &directory,
            Some(&fixture.database_id),
        )
        .unwrap();
        assert_eq!(verified.schema_version, 1);

        let mut db = fixture.installation.open();
        if version == 1 {
            assert!(matches!(
                db.status(),
                Status::Ready {
                    schema_version: 1,
                    ..
                }
            ));
        } else {
            // The committed newer schema is refused by this build rather than served partially.
            assert!(matches!(
                db.status(),
                Status::RecoveryRequired {
                    reason: Failure::SchemaUnsupported
                }
            ));
            upgrade(&mut db, &safety).unwrap();
        }
        assert_eq!(schema(db.connection.as_ref().unwrap()).unwrap(), version);
        assert!(*keys::load(&directory).unwrap() == *key);
    }
}

/// Recovers and verifies in another new process, as a real restart does. The macOS Keychain caches
/// items per process, so this long-lived test process must not read a key another process changed.
fn restart_and_assert_restored(fixture: &Fixture, old_key: &Key) {
    let old_key = hex(old_key);
    let code = probe(
        &fixture.installation.directory(),
        "verify-restored",
        "",
        &[
            ("DUKKANA_TEST_DATABASE_ID", fixture.database_id.as_ref()),
            ("DUKKANA_TEST_IDENTITY", fixture.identity.as_str().as_ref()),
            ("DUKKANA_TEST_OLD_KEY", old_key.as_ref()),
        ],
    );
    assert_eq!(code, Some(0), "restart did not reach the restored state");
}

fn interrupt_restore(fixture: &Fixture, fault: &str) {
    interrupt(
        &fixture.installation.directory(),
        "restore",
        fault,
        &[
            ("DUKKANA_TEST_ARCHIVE", fixture.archive.as_os_str()),
            ("DUKKANA_TEST_IDENTITY", fixture.identity.as_str().as_ref()),
        ],
    );
}

const BEFORE_SWAP: [&str; 3] = [
    "restore_before_publish",
    "restore_after_publish",
    "restore_before_swap",
];
const AFTER_SWAP: [&str; 3] = [
    "restore_after_swap",
    "restore_after_key_promote",
    "restore_after_retire",
];

#[test]
fn interrupted_restore_of_a_healthy_installation_recovers_old_or_new_state() {
    for fault in BEFORE_SWAP.into_iter().chain(AFTER_SWAP) {
        let fixture = fixture();
        let directory = fixture.installation.directory();
        let old_key = keys::load(&directory).unwrap();
        interrupt_restore(&fixture, fault);
        if AFTER_SWAP.contains(&fault) {
            restart_and_assert_restored(&fixture, &old_key);
        } else {
            let mut db = fixture.installation.open();
            assert!(matches!(db.status(), Status::Ready { .. }), "{fault}");
            let later: u32 = db
                .connection
                .as_ref()
                .unwrap()
                .query_row(
                    "SELECT count(*) FROM audit_events WHERE operation='later_marker'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(later, 1, "{fault}");
            assert!(*keys::load(&directory).unwrap() == *old_key, "{fault}");
            assert!(!directory.join("restore.pending").exists());
            assert!(!directory.join("restore.retired").exists());
            assert!(matches!(
                keys::load(&directory.join("restore.pending")),
                Err(Failure::KeyMissing)
            ));
        }
    }
}

#[test]
fn interrupted_exceptional_restore_keeps_the_old_files_or_completes() {
    for fault in ["preservation_after_copy"]
        .into_iter()
        .chain(BEFORE_SWAP)
        .chain(AFTER_SWAP)
    {
        let fixture = fixture();
        let directory = fixture.installation.directory();
        damage(&fixture, Damage::TruncatedDatabase);
        let before = files(&directory);
        let old_key = keys::load(&directory).unwrap();
        interrupt_restore(&fixture, fault);
        if AFTER_SWAP.contains(&fault) {
            restart_and_assert_restored(&fixture, &old_key);
        } else {
            let mut db = fixture.installation.open();
            assert!(
                matches!(
                    db.status(),
                    Status::RecoveryRequired {
                        reason: Failure::DatabaseInvalid
                    }
                ),
                "{fault}"
            );
            let mut after = files(&directory);
            // An abrupt exit can leave the encrypted verification stage behind.
            // `-shm` is SQLite's rebuildable index; reopening the damaged database rewrites it.
            after
                .retain(|name, _| !name.starts_with("backup-stage-") && name != "protected.db-shm");
            let mut before = before.clone();
            before.remove("protected.db-shm");
            let differs: Vec<&String> = after
                .keys()
                .chain(before.keys())
                .filter(|name| after.get(*name) != before.get(*name))
                .collect();
            assert!(after == before, "{fault} {differs:?}");
            assert!(*keys::load(&directory).unwrap() == *old_key, "{fault}");
            assert!(matches!(
                restore(&fixture, &mut db, true, None),
                Ok(Status::Ready { .. })
            ));
            drop(db);
            assert_restored(&fixture);
        }
        let preserved = fixture.installation.preserved();
        assert!(!preserved.is_empty(), "{fault}");
        for copy in preserved {
            assert!(files(&copy)[DATABASE] == before[DATABASE], "{fault}");
        }
    }
}
