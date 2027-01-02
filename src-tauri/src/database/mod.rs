//! Local database ownership and setup lifecycle. Only IPC setup explicitly returns a recovery key.
/// Test-only abrupt process exit at a durable boundary. Expands to nothing in release builds.
macro_rules! fault_point {
    ($name:literal) => {
        #[cfg(test)]
        if std::env::var("DUKKANA_TEST_FAULT").as_deref() == Ok($name) {
            std::process::exit(86);
        }
    };
}

pub mod backup;
#[cfg(all(test, any(target_os = "macos", windows)))]
mod interruption_tests;
mod keys;
mod migrations;
mod preservation;
mod recovery;
use migrations::{validate_schema, SCHEMA_VERSION};
pub use recovery::set_resource_directory;
use rusqlite::{config::DbConfig, Connection, OpenFlags};
use serde::Serialize;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
use zeroize::Zeroizing;

type Key = [u8; 32];
type Result<T> = std::result::Result<T, Failure>;
const DATABASE: &str = "protected.db";
const DATABASE_SIDECARS: [&str; 3] = [
    "protected.db-wal",
    "protected.db-shm",
    "protected.db-journal",
];
const STAGING: &str = "initializing.db";
/// Files that must never be replayed onto, or left beside, an exceptionally restored database.
const STALE_FILES: [&str; 8] = [
    "protected.db-wal",
    "protected.db-shm",
    "protected.db-journal",
    STAGING,
    "initializing.db-wal",
    "initializing.db-shm",
    "initializing.db-journal",
    "initializing.pending",
];
/// DPAPI keeps the operating key beside the database; elsewhere these never exist.
const WINDOWS_KEY_FILES: [&str; 2] = ["protected-key.blob", "protected-key.pending"];
/// Failures the Audit Log cannot record because the database is not open (story 68).
const DIAGNOSTICS_FILE: &str = "diagnostics.log";
const MAX_DIAGNOSTICS_BYTES: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    StorageUnavailable,
    AlreadyOwned,
    KeyMissing,
    KeyDenied,
    KeyUnavailable,
    KeyInvalid,
    DatabaseMissing,
    DatabaseInvalid,
    EncryptionUnavailable,
    SchemaUnsupported,
    MigrationFailed,
    OperationFailed,
    RecoveryHelperUnavailable,
    BackupTargetUnavailable,
    BackupTargetFull,
    BackupTooLarge,
    BackupVerificationFailed,
    BackupInProgress,
    RestoreSafetyBackupFailed,
    RestoreSafetyBackupFull,
    RestoreSafetyBackupUnavailable,
    RestoreConfirmationRequired,
    RestorePreservationFailed,
    RestorePreservationFull,
    RestorePreservationUnavailable,
}

#[derive(Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Status {
    SetupRequired,
    ConfirmationRequired,
    Ready {
        database_id: String,
        schema_version: u32,
    },
    RecoveryRequired {
        reason: Failure,
    },
}

/// Re-display outcome. It deliberately has no variant that can carry a key: M1 has no approved
/// operating-system verification, so access is deferred to M2 (ADR 0007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryKeyRedisplay {
    VerificationUnavailable,
}

pub struct Database {
    directory: PathBuf,
    // The connection drops before the exclusive directory lock is released.
    connection: Option<Connection>,
    _owner: File,
    maintenance_busy: Arc<AtomicBool>,
}

/// Guards against conflicting concurrent backup or maintenance runs on a `Database`.
pub struct MaintenanceGuard(Arc<AtomicBool>);

impl Drop for MaintenanceGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn random_key() -> Result<Zeroizing<Key>> {
    let mut key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).map_err(|_| Failure::OperationFailed)?;
    Ok(key)
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(result, "{byte:02x}").expect("writing to a String cannot fail");
    }
    result
}

fn exists(path: &Path) -> Result<bool> {
    path.try_exists().map_err(|_| Failure::StorageUnavailable)
}

fn check_orphaned_database(directory: &Path) -> Result<()> {
    for name in [
        "protected.db-wal",
        "protected.db-shm",
        "protected.db-journal",
    ] {
        if exists(&directory.join(name))? {
            return Err(Failure::DatabaseMissing);
        }
    }
    let stage = directory.join(STAGING);
    match fs::symlink_metadata(directory.join("initializing.pending")) {
        Ok(metadata) if metadata.is_file() && metadata.len() == 0 && !exists(&stage)? => (),
        Ok(_) => return Err(Failure::DatabaseInvalid),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        Err(_) => return Err(Failure::StorageUnavailable),
    }
    let journal = exists(&directory.join("initializing.db-journal"))?;
    if exists(&directory.join("initializing.db-wal"))?
        || exists(&directory.join("initializing.db-shm"))?
        || (journal && !exists(&stage)?)
    {
        return Err(Failure::DatabaseInvalid);
    }
    Ok(())
}

fn connect(path: &Path, key: &Key) -> Result<Connection> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
        .map_err(|_| Failure::DatabaseInvalid)?;
    // A rejected open must leave the WAL untouched. A verified open re-enables checkpointing.
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
        .map_err(|_| Failure::OperationFailed)?;
    db.key(None::<&str>, key, false)
        .map_err(|_| Failure::KeyInvalid)?;
    for pragma in [
        "cipher_version",
        "cipher_provider_version",
        "cipher_provider",
    ] {
        let value: String = db
            .pragma_query_value(None, pragma, |row| row.get(0))
            .map_err(|_| Failure::EncryptionUnavailable)?;
        if value.is_empty() || (pragma == "cipher_provider" && value != "openssl") {
            return Err(Failure::EncryptionUnavailable);
        }
    }
    db.busy_timeout(Duration::from_secs(5))
        .map_err(|_| Failure::OperationFailed)?;
    db.query_row("SELECT count(*) FROM sqlite_schema", [], |row| {
        row.get::<_, u32>(0)
    })
    .map_err(|_| Failure::DatabaseInvalid)?;
    db.pragma_update(None, "foreign_keys", true)
        .map_err(|_| Failure::OperationFailed)?;
    db.pragma_update(None, "recursive_triggers", true)
        .map_err(|_| Failure::OperationFailed)?;
    db.pragma_update(None, "temp_store", "MEMORY")
        .map_err(|_| Failure::OperationFailed)?;
    db.pragma_update(None, "synchronous", "FULL")
        .map_err(|_| Failure::OperationFailed)?;
    Ok(db)
}

fn sync_directory(path: &Path) -> Result<()> {
    #[cfg(unix)]
    File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| Failure::StorageUnavailable)?;
    #[cfg(windows)]
    let _ = path; // Windows publication is write-through; directory FlushFileBuffers is unsupported.
    Ok(())
}

fn publish_file(from: &Path, to: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::{
            core::PCWSTR,
            Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH},
        };
        let from: Vec<u16> = from.as_os_str().encode_wide().chain([0]).collect();
        let to: Vec<u16> = to.as_os_str().encode_wide().chain([0]).collect();
        unsafe {
            MoveFileExW(
                PCWSTR(from.as_ptr()),
                PCWSTR(to.as_ptr()),
                MOVEFILE_WRITE_THROUGH,
            )
        }
        .map_err(|_| Failure::StorageUnavailable)
    }
    #[cfg(not(windows))]
    {
        fs::rename(from, to).map_err(|_| Failure::StorageUnavailable)
    }
}

pub(super) fn replace_file(from: &Path, to: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::{
            core::PCWSTR,
            Win32::Storage::FileSystem::{
                MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
            },
        };
        let from: Vec<u16> = from.as_os_str().encode_wide().chain([0]).collect();
        let to: Vec<u16> = to.as_os_str().encode_wide().chain([0]).collect();
        unsafe {
            MoveFileExW(
                PCWSTR(from.as_ptr()),
                PCWSTR(to.as_ptr()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        }
        .map_err(|_| Failure::StorageUnavailable)
    }
    #[cfg(not(windows))]
    {
        fs::rename(from, to).map_err(|_| Failure::StorageUnavailable)?;
        if let Some(parent) = to.parent() {
            sync_directory(parent)?;
        }
        Ok(())
    }
}

/// Moves stale files into the pending directory so SQLite cannot replay them after the swap.
fn set_aside_stale_files(directory: &Path, pending: &Path) -> Result<()> {
    for name in STALE_FILES {
        let from = directory.join(name);
        match fs::symlink_metadata(&from) {
            Ok(_) => publish_file(&from, &pending.join(format!("stale-{name}")))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err(Failure::StorageUnavailable),
        }
    }
    sync_directory(pending)?;
    sync_directory(directory)
}

/// Undoes `set_aside_stale_files` when the database was never swapped.
fn return_stale_files(directory: &Path, pending: &Path) -> Result<()> {
    for name in STALE_FILES {
        let from = pending.join(format!("stale-{name}"));
        if exists(&from)? {
            replace_file(&from, &directory.join(name))?;
        }
    }
    sync_directory(pending)
}

fn same_contents(left: &Path, right: &Path) -> Result<bool> {
    let open = |path: &Path| File::open(path).map_err(|_| Failure::StorageUnavailable);
    let (mut left, mut right) = (open(left)?, open(right)?);
    let (mut first, mut second) = (Vec::new(), Vec::new());
    loop {
        first.clear();
        second.clear();
        (&mut left)
            .take(65_536)
            .read_to_end(&mut first)
            .and_then(|_| (&mut right).take(65_536).read_to_end(&mut second))
            .map_err(|_| Failure::StorageUnavailable)?;
        if first != second {
            return Ok(false);
        }
        if first.is_empty() {
            return Ok(true);
        }
    }
}

/// Windows FlushFileBuffers (called by sync_all) requires write access.
fn sync_file(path: &Path) -> Result<()> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .and_then(|file| file.sync_all())
        .map_err(|_| Failure::StorageUnavailable)
}

/// Story 60: only damaged or unavailable data/key justifies replacement without a Safety Backup.
/// Other reasons (blocked migration backup, unavailable storage or runtime) keep failing closed.
fn allows_exceptional_restore(reason: Failure) -> bool {
    matches!(
        reason,
        Failure::KeyMissing
            | Failure::KeyDenied
            | Failure::KeyUnavailable
            | Failure::KeyInvalid
            | Failure::DatabaseMissing
            | Failure::DatabaseInvalid
            | Failure::SchemaUnsupported
            | Failure::MigrationFailed
    )
}

fn quick_check(db: &Connection) -> Result<()> {
    let check: String = db
        .pragma_query_value(None, "quick_check", |row| row.get(0))
        .map_err(|_| Failure::DatabaseInvalid)?;
    if check != "ok" {
        return Err(Failure::DatabaseInvalid);
    }
    Ok(())
}

fn verify_file(path: &Path) -> Result<()> {
    let mut file = File::open(path).map_err(|_| Failure::DatabaseInvalid)?;
    let length = file.metadata().map_err(|_| Failure::DatabaseInvalid)?.len();
    let mut header = [0; 16];
    file.read_exact(&mut header)
        .map_err(|_| Failure::DatabaseInvalid)?;
    if length < 4096 || length % 4096 != 0 || &header == b"SQLite format 3\0" {
        return Err(Failure::DatabaseInvalid);
    }
    Ok(())
}

fn schema(db: &Connection) -> Result<u32> {
    db.pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| Failure::SchemaUnsupported)
}

/// Reports a failure on stderr and in `DIAGNOSTICS_FILE`, because release builds on Windows have
/// no console. Only fixed event names and failure codes are accepted, never paths, keys, SQL or
/// error text. Best effort: a logging failure must not change the outcome of the operation.
fn log_diagnostic(
    directory: &Path,
    event: &'static str,
    reason: Failure,
    schema_version: Option<u32>,
) {
    let version = schema_version.map_or(String::new(), |value| format!(" schema_version={value}"));
    let entry = format!("event={event} reason={reason:?}{version}\n");
    let _ = std::io::stderr().write_all(format!("database {entry}").as_bytes());
    let now = Connection::open_in_memory()
        .map_err(|_| Failure::OperationFailed)
        .and_then(|clock| backup::utc_now(&clock))
        .unwrap_or_else(|_| "unknown-time".to_owned());
    let _ = append_diagnostic(&directory.join(DIAGNOSTICS_FILE), &format!("{now} {entry}"));
}

/// Appends one entry, first dropping the earlier ones when the size limit would be exceeded.
fn append_diagnostic(path: &Path, entry: &str) -> std::io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.is_file() || backup::is_link(&metadata) => {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
        _ => (),
    }
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    if file.metadata()?.len() + entry.len() as u64 > MAX_DIAGNOSTICS_BYTES {
        file.set_len(0)?;
    }
    file.seek(SeekFrom::End(0))?;
    file.write_all(entry.as_bytes())
}

fn valid_identity(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn audit(db: &Connection, operation: &str, outcome: &str) -> Result<()> {
    db.execute(
        "INSERT INTO audit_events(operation,outcome) VALUES (?,?)",
        [operation, outcome],
    )
    .map_err(|_| Failure::OperationFailed)?;
    Ok(())
}

fn record_open(db: &mut Connection) -> Result<()> {
    let tx = db.transaction().map_err(|_| Failure::OperationFailed)?;
    audit(&tx, "key_access", "success")?;
    audit(&tx, "database_open", "success")?;
    tx.commit().map_err(|_| Failure::OperationFailed)
}

fn configure(db: &Connection) -> Result<()> {
    let mode: String = db
        .query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))
        .map_err(|_| Failure::OperationFailed)?;
    if mode != "wal" {
        return Err(Failure::OperationFailed);
    }
    Ok(())
}

impl Database {
    pub fn acquire(directory: &Path) -> Result<Self> {
        Self::take_ownership(directory).inspect_err(|&reason| {
            // A second instance is normal, and the directory belongs to the first one.
            if reason != Failure::AlreadyOwned {
                log_diagnostic(directory, "database_acquire", reason, None);
            }
        })
    }

    fn take_ownership(directory: &Path) -> Result<Self> {
        fs::create_dir_all(directory).map_err(|_| Failure::StorageUnavailable)?;
        if let Some(parent) = directory.parent() {
            sync_directory(parent)?;
        }
        sync_directory(directory)?;
        let directory = directory
            .canonicalize()
            .map_err(|_| Failure::StorageUnavailable)?;
        let owner = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("owner.lock"))
            .map_err(|_| Failure::StorageUnavailable)?;
        owner.try_lock().map_err(|error| match error {
            std::fs::TryLockError::WouldBlock => Failure::AlreadyOwned,
            _ => Failure::StorageUnavailable,
        })?;
        backup::remove_abandoned_staging(&directory);
        Ok(Self {
            directory,
            connection: None,
            _owner: owner,
            maintenance_busy: Arc::new(AtomicBool::new(false)),
        })
    }

    fn open(&mut self) -> Result<()> {
        self.open_with_key_store(keys::load)
    }

    fn open_with_key_store(
        &mut self,
        load: impl FnOnce(&Path) -> Result<Zeroizing<Key>>,
    ) -> Result<()> {
        self.open_with_key_store_and_plan(load, &migrations::PRODUCTION_PLAN, None)
    }

    fn open_with_key_store_and_plan(
        &mut self,
        load: impl FnOnce(&Path) -> Result<Zeroizing<Key>>,
        plan: &migrations::MigrationPlan<'_>,
        safety_backup_target: Option<&Path>,
    ) -> Result<()> {
        let path = self.directory.join(DATABASE);
        let log = |event| {
            let directory = &self.directory;
            move |&reason: &Failure| log_diagnostic(directory, event, reason, None)
        };
        verify_file(&path).inspect_err(log("database_file"))?;
        let key = load(&self.directory).inspect_err(log("key_load"))?;
        let mut db = connect(&path, &key).inspect_err(log("database_connect"))?;
        let current_version = schema(&db).inspect_err(log("schema_read"))?;
        // Reject unsupported newer or too-old schemas before configuring WAL or writing anything.
        if current_version == 0
            || current_version < plan.min_supported_version
            || current_version > plan.target_version
        {
            log_diagnostic(
                &self.directory,
                "schema_rejected",
                Failure::SchemaUnsupported,
                Some(current_version),
            );
            return Err(Failure::SchemaUnsupported);
        }
        quick_check(&db).inspect_err(|&reason| {
            log_diagnostic(
                &self.directory,
                "database_open",
                reason,
                Some(current_version),
            );
        })?;
        if current_version < plan.target_version {
            self.upgrade_connection(&mut db, current_version, plan, safety_backup_target)?;
        }
        if let Err(reason) = migrations::validate_schema_objects(&db, plan.objects) {
            if migrations::audit_schema_valid_for(&db, plan.audit_objects) {
                let _ = audit(&db, "database_open", "failure");
            }
            log_diagnostic(
                &self.directory,
                "schema_validation",
                reason,
                Some(plan.target_version),
            );
            return Err(reason);
        }
        // Once the current audit schema and integrity are verified, failures can be recorded safely.
        if let Err(reason) = Self::connection_status_for(&db, plan.target_version)
            .and_then(|_| Self::verify_recovery_binding(&db))
        {
            let _ = audit(&db, "database_open", "failure");
            log_diagnostic(
                &self.directory,
                "metadata_validation",
                reason,
                Some(plan.target_version),
            );
            return Err(reason);
        }
        if let Err(reason) = configure(&db) {
            let _ = audit(&db, "database_open", "failure");
            log_diagnostic(
                &self.directory,
                "wal_configure",
                reason,
                Some(plan.target_version),
            );
            return Err(reason);
        }
        let recorded = record_open(&mut db);
        if let Err(reason) = recorded {
            let _ = audit(&db, "database_open", "failure");
            log_diagnostic(
                &self.directory,
                "audit_open",
                reason,
                Some(plan.target_version),
            );
            return Err(reason);
        }
        db.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, false)
            .map_err(|_| Failure::OperationFailed)?;
        self.connection = Some(db);
        Ok(())
    }

    fn upgrade_connection(
        &self,
        db: &mut Connection,
        current_version: u32,
        plan: &migrations::MigrationPlan<'_>,
        safety_backup_target: Option<&Path>,
    ) -> Result<()> {
        let audit_valid = migrations::audit_schema_valid_for(db, plan.audit_objects);
        if let Err(reason) = Self::connection_status_for(db, current_version)
            .and_then(|_| Self::verify_recovery_binding(db))
        {
            if audit_valid {
                let _ = audit(db, "schema_migration", "failure");
            }
            log_diagnostic(
                &self.directory,
                "upgrade_preflight",
                reason,
                Some(current_version),
            );
            return Err(reason);
        }
        // A verified Safety Backup MUST succeed before any schema migration runs.
        if let Err(reason) = self.create_backup_on_connection(
            db,
            safety_backup_target,
            backup::BackupKind::Safety,
            audit_valid,
            |_| {},
        ) {
            if audit_valid {
                let _ = audit(db, "schema_migration", "blocked");
            }
            log_diagnostic(
                &self.directory,
                "upgrade_backup_blocked",
                reason,
                Some(current_version),
            );
            return Err(reason);
        }
        let result = migrations::run_upgrade(db, current_version, plan, |tx| {
            Self::connection_status_for(tx, plan.target_version)
                .and_then(|_| Self::verify_recovery_binding(tx))
                .map_err(|_| Failure::MigrationFailed)?;
            audit(tx, "schema_migration", "success").map_err(|_| Failure::MigrationFailed)
        });
        if let Err(reason) = result {
            if migrations::audit_schema_valid_for(db, plan.audit_objects) {
                let _ = audit(db, "schema_migration", "failure");
            }
            log_diagnostic(
                &self.directory,
                "upgrade_failed",
                reason,
                Some(current_version),
            );
            return Err(reason);
        }
        Ok(())
    }

    fn connection_status(db: &Connection) -> Result<Status> {
        Self::connection_status_for(db, SCHEMA_VERSION)
    }

    fn connection_status_for(db: &Connection, schema_version: u32) -> Result<Status> {
        let (id, key_id, recovery_id, saved, format, recovery_format, recipient): (String, String, String, i64, String, String, String) = db.query_row("SELECT database_id,database_key_id,recovery_key_id,recovery_saved,encryption_format,recovery_format,recovery_recipient FROM database_metadata WHERE singleton=1", [], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?,row.get(5)?,row.get(6)?))).map_err(|_| Failure::DatabaseInvalid)?;
        let identity = Zeroizing::new(
            db.query_row(
                "SELECT recovery_key FROM database_metadata WHERE singleton=1",
                [],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .map_err(|_| Failure::DatabaseInvalid)?,
        );
        let count: u32 = db
            .query_row("SELECT count(*) FROM database_metadata", [], |row| {
                row.get(0)
            })
            .map_err(|_| Failure::DatabaseInvalid)?;
        if count != 1
            || !valid_identity(&id)
            || !valid_identity(&key_id)
            || !valid_identity(&recovery_id)
            || id == key_id
            || id == recovery_id
            || key_id == recovery_id
            || !matches!(saved, 0 | 1)
            || !recovery::identity_valid(&identity)
            || !recovery::recipient_valid(&recipient)
            || format != "sqlcipher-4"
            || recovery_format != recovery::FORMAT
        {
            return Err(Failure::DatabaseInvalid);
        }
        Ok(if saved == 1 {
            Status::Ready {
                database_id: id,
                schema_version,
            }
        } else {
            Status::ConfirmationRequired
        })
    }

    fn verify_recovery_binding(db: &Connection) -> Result<()> {
        let (identity, recipient) = db
            .query_row(
                "SELECT recovery_key,recovery_recipient FROM database_metadata WHERE singleton=1",
                [],
                |row| {
                    Ok((
                        Zeroizing::new(row.get::<_, Vec<u8>>(0)?),
                        row.get::<_, String>(1)?,
                    ))
                },
            )
            .map_err(|_| Failure::DatabaseInvalid)?;
        recovery::verify_binding(&identity, &recipient)
    }

    pub fn status(&mut self) -> Status {
        self.status_result()
            .unwrap_or_else(|reason| Status::RecoveryRequired { reason })
    }

    fn status_result(&mut self) -> Result<Status> {
        if self.connection.is_none() {
            self.finish_pending_restore().inspect_err(|&reason| {
                log_diagnostic(&self.directory, "pending_restore", reason, None);
            })?;
            if exists(&self.directory.join(DATABASE))? {
                self.open()?;
            } else if exists(&self.directory.join(STAGING))? {
                self.initialize()?;
            } else {
                return check_orphaned_database(&self.directory)
                    .and_then(|()| match keys::load(&self.directory) {
                        Err(Failure::KeyMissing) => Ok(Status::SetupRequired),
                        Ok(_) => Err(Failure::DatabaseMissing),
                        Err(reason) => Err(reason),
                    })
                    .inspect_err(|&reason| {
                        log_diagnostic(&self.directory, "database_lookup", reason, None);
                    });
            }
        }
        Self::connection_status(self.connection.as_ref().ok_or(Failure::DatabaseMissing)?)
    }

    /// The pending directory is published with a verified database already inside it.
    /// Its database disappears only when atomically installed at the canonical path.
    fn finish_pending_restore(&self) -> Result<()> {
        let pending = self.directory.join("restore.pending");
        let retired = self.directory.join("restore.retired");
        if !exists(&pending)? {
            if exists(&retired)? {
                keys::delete(&pending)?;
                fs::remove_dir_all(&retired).map_err(|_| Failure::StorageUnavailable)?;
                sync_directory(&self.directory)?;
            }
            return Ok(());
        }
        let path = self.directory.join(DATABASE);
        if !exists(&pending.join("verified-snapshot.db"))? {
            let key = match keys::load(&pending) {
                Ok(key) => key,
                Err(Failure::KeyMissing) => keys::load(&self.directory)?,
                Err(reason) => return Err(reason),
            };
            let db = connect(&path, &key)?;
            quick_check(&db)?;
            validate_schema(&db)?;
            drop(db);
            keys::replace(&self.directory, &key)?;
            fault_point!("restore_after_key_promote");
            let protected = keys::load(&self.directory)?;
            drop(connect(&path, &protected)?);
        } else {
            // Identical files mean the swap already happened despite the remaining pending entry.
            if !exists(&path)? || !same_contents(&path, &pending.join("verified-snapshot.db"))? {
                return_stale_files(&self.directory, &pending)?;
            }
        }
        if exists(&pending.join("verified-snapshot.db"))? && exists(&path)? {
            // A rare cross-directory rename split-brain could leave verified-snapshot.db in
            // pending while protected.db already points at the new database. Verify the canonical
            // key opens protected.db before retiring pending; otherwise try the pending key.
            let canonical_ok = keys::load(&self.directory)
                .and_then(|key| connect(&path, &key))
                .is_ok();
            if !canonical_ok {
                if let Ok(pending_key) = keys::load(&pending) {
                    if let Ok(db) = connect(&path, &pending_key) {
                        quick_check(&db)?;
                        validate_schema(&db)?;
                        drop(db);
                        keys::replace(&self.directory, &pending_key)?;
                        let protected = keys::load(&self.directory)?;
                        drop(connect(&path, &protected)?);
                    }
                }
            }
        }
        // Retire the marker atomically before removing files. A crash while cleaning up
        // cannot be mistaken for a successful database swap.
        publish_file(&pending, &retired)?;
        sync_directory(&self.directory)?;
        fault_point!("restore_after_retire");
        keys::delete(&pending)?;
        fs::remove_dir_all(&retired).map_err(|_| Failure::StorageUnavailable)?;
        sync_directory(&self.directory)
    }

    pub fn restore_backup(
        &mut self,
        archive: &Path,
        identity: Zeroizing<String>,
        confirmed: bool,
        safety_target: Option<&Path>,
    ) -> Result<Status> {
        let _guard = self.acquire_maintenance_guard()?;
        let result = self.restore_backup_inner(archive, identity, confirmed, safety_target);
        if let Err(reason) = &result {
            if let Some(db) = &self.connection {
                let _ = audit(db, "restore", "failure");
            } else {
                log_diagnostic(&self.directory, "restore", *reason, None);
            }
        }
        result
    }

    fn restore_backup_inner(
        &mut self,
        archive: &Path,
        identity: Zeroizing<String>,
        confirmed: bool,
        safety_target: Option<&Path>,
    ) -> Result<Status> {
        if !recovery::identity_valid(identity.as_bytes()) {
            return Err(Failure::BackupVerificationFailed);
        }
        let (stage, key, metadata) =
            backup::stage_archive(archive, identity.as_bytes(), &self.directory)?;
        let staged = stage.path().join("verified-snapshot.db");
        let mut db = connect(&staged, &key)?;
        // The activation protocol moves one complete file. Any staged journal must be
        // checkpointed before migrations and the restore audit are committed.
        let journal_mode: String = db
            .query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))
            .map_err(|_| Failure::BackupVerificationFailed)?;
        if journal_mode != "delete" {
            return Err(Failure::BackupVerificationFailed);
        }
        let plan = &migrations::PRODUCTION_PLAN;
        if metadata.schema_version < plan.min_supported_version {
            return Err(Failure::SchemaUnsupported);
        }
        if metadata.schema_version < plan.target_version {
            migrations::run_upgrade(&mut db, metadata.schema_version, plan, |tx| {
                audit(tx, "schema_migration", "success")
            })?;
        }
        validate_schema(&db)?;
        migrations::foreign_key_check(&db)?;
        Self::verify_recovery_binding(&db)?;
        let stored_identity = Zeroizing::new(
            db.query_row(
                "SELECT recovery_key FROM database_metadata WHERE singleton=1",
                [],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .map_err(|_| Failure::BackupVerificationFailed)?,
        );
        if stored_identity.as_slice() != identity.as_bytes() {
            return Err(Failure::BackupVerificationFailed);
        }
        drop(stored_identity);
        drop(identity);
        let Status::Ready { database_id, .. } = Self::connection_status(&db)? else {
            return Err(Failure::BackupVerificationFailed);
        };
        if database_id != metadata.database_id {
            return Err(Failure::BackupVerificationFailed);
        }
        audit(&db, "restore", "success")?;
        quick_check(&db)?;
        drop(db);
        sync_file(&staged)?;
        sync_directory(stage.path())?;

        let pending = self.directory.join("restore.pending");
        let mut exceptional = false;
        match self.status_result() {
            Ok(Status::Ready { .. }) => {
                if !confirmed {
                    return Err(Failure::RestoreConfirmationRequired);
                }
                let db = self.connection.as_ref().ok_or(Failure::DatabaseMissing)?;
                self.create_backup_on_connection(
                    db,
                    safety_target,
                    backup::BackupKind::Safety,
                    true,
                    |_| {},
                )
                .map_err(|reason| match reason {
                    Failure::BackupTargetFull => Failure::RestoreSafetyBackupFull,
                    Failure::BackupTargetUnavailable => Failure::RestoreSafetyBackupUnavailable,
                    _ => Failure::RestoreSafetyBackupFailed,
                })?;
                // Close WAL cleanly before replacing the main database. No concurrent
                // operations can run while the maintenance and database guards are held.
                let journal_mode: String = db
                    .query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))
                    .map_err(|_| Failure::OperationFailed)?;
                if journal_mode != "delete" {
                    return Err(Failure::OperationFailed);
                }
                self.connection.take();
            }
            Ok(Status::SetupRequired) => (),
            Ok(_) => return Err(Failure::OperationFailed),
            Err(reason) if allows_exceptional_restore(reason) => {
                if !confirmed {
                    return Err(Failure::RestoreConfirmationRequired);
                }
                self.preserve_unreadable(safety_target)
                    .inspect_err(|&failure| {
                        log_diagnostic(&self.directory, "restore_preservation", failure, None);
                    })?;
                let db = connect(&staged, &key)?;
                audit(&db, "restore_preservation", "success")?;
                drop(db);
                sync_file(&staged)?;
                exceptional = true;
            }
            Err(reason) => return Err(reason),
        }
        fault_point!("restore_before_publish");
        if let Err(reason) =
            publish_file(stage.path(), &pending).and_then(|()| sync_directory(&self.directory))
        {
            // Reopen the live database if it was closed so restore_backup records restore:failure.
            let _ = self.status_result();
            return Err(reason);
        }
        fault_point!("restore_after_publish");
        let activation = (|| {
            keys::store(&pending, &key)?;
            let protected = keys::load(&pending)?;
            drop(connect(&pending.join("verified-snapshot.db"), &protected)?);
            if exceptional {
                set_aside_stale_files(&self.directory, &pending)?;
            }
            for sidecar in DATABASE_SIDECARS {
                if exists(&self.directory.join(sidecar))? {
                    return Err(Failure::OperationFailed);
                }
            }
            fault_point!("restore_before_swap");
            replace_file(
                &pending.join("verified-snapshot.db"),
                &self.directory.join(DATABASE),
            )?;
            fault_point!("restore_after_swap");
            sync_directory(&pending)?;
            Ok(())
        })();
        // Even when replacement reports a sync error, the durable marker determines which
        // database/key pair is active. Never remove the pending key before this is resolved.
        let swapped = !exists(&pending.join("verified-snapshot.db"))?;
        self.finish_pending_restore()?;
        if !swapped {
            // Reopen the old pair so the caller can audit the failed attempt and continue.
            let _ = self.status_result();
            activation?;
        }
        self.status_result()
    }

    /// Copies unreadable data and its key association aside. Only after that succeeds are
    /// leftovers of an unresolved earlier restore cleared. Originals are otherwise untouched.
    fn preserve_unreadable(&mut self, target: Option<&Path>) -> Result<()> {
        if let Some(db) = self.connection.take() {
            db.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
                .map_err(|_| Failure::OperationFailed)?;
        }
        preservation::preserve(&self.directory, &self.default_backup_directory(), target)?;
        let pending = self.directory.join("restore.pending");
        let mut leftover = false;
        for directory in [&pending, &self.directory.join("restore.retired")] {
            if exists(directory)? {
                fs::remove_dir_all(directory).map_err(|_| Failure::StorageUnavailable)?;
                leftover = true;
            }
        }
        if leftover {
            keys::delete(&pending)?;
            sync_directory(&self.directory)?;
        }
        Ok(())
    }

    pub fn initialize(&mut self) -> Result<()> {
        self.initialize_with_recovery(recovery::generate)
            .inspect_err(|&reason| {
                log_diagnostic(&self.directory, "database_setup", reason, None);
            })
    }

    fn initialize_with_recovery(
        &mut self,
        generate: impl FnOnce() -> Result<(Zeroizing<Vec<u8>>, String)>,
    ) -> Result<()> {
        if self.connection.is_some() {
            return Ok(());
        }
        self.finish_pending_restore()?;
        let final_path = self.directory.join(DATABASE);
        if exists(&final_path)? {
            return self.open();
        }
        check_orphaned_database(&self.directory)?;
        let stage = self.directory.join(STAGING);
        let journal_path = self.directory.join("initializing.db-journal");
        let journal = exists(&journal_path)?;
        let key = match keys::load(&self.directory) {
            Ok(key) if exists(&stage)? => key,
            Ok(_) => return Err(Failure::DatabaseMissing),
            Err(Failure::KeyMissing) => {
                if exists(&stage)? {
                    if journal
                        || fs::metadata(&stage)
                            .map_err(|_| Failure::StorageUnavailable)?
                            .len()
                            != 0
                    {
                        return Err(Failure::KeyMissing);
                    }
                } else {
                    // Publish a durable empty stage before creating the operating key.
                    let pending = self.directory.join("initializing.pending");
                    let file = match fs::symlink_metadata(&pending) {
                        Ok(metadata) if metadata.is_file() && metadata.len() == 0 => {
                            OpenOptions::new()
                                .write(true)
                                .open(&pending)
                                .map_err(|_| Failure::StorageUnavailable)?
                        }
                        Ok(_) => return Err(Failure::DatabaseInvalid),
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                            OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .open(&pending)
                                .map_err(|_| Failure::StorageUnavailable)?
                        }
                        Err(_) => return Err(Failure::StorageUnavailable),
                    };
                    file.sync_all().map_err(|_| Failure::StorageUnavailable)?;
                    drop(file);
                    publish_file(&pending, &stage)?;
                }
                sync_directory(&self.directory)?;
                let key = random_key()?;
                fault_point!("init_before_key");
                keys::store(&self.directory, &key)?;
                fault_point!("init_after_key");
                key
            }
            Err(reason) => return Err(reason),
        };
        let length = fs::metadata(&stage)
            .map_err(|_| Failure::StorageUnavailable)?
            .len();
        let mut empty_origin = false;
        let mut empty_journal = false;
        if journal {
            // Only attempt recovery of a short main file with a hot rollback journal,
            // or a zero-byte stage with a pre-header/cold empty-origin journal.
            // An arbitrary sidecar is not evidence of a valid recovery.
            let journal_length = fs::metadata(&journal_path)
                .map_err(|_| Failure::StorageUnavailable)?
                .len();
            if length == 0 && journal_length == 0 {
                // Created by sqlite3JournalOpen before writeJournalHdr.
                // unixAccess(SQLITE_ACCESS_EXISTS) ignores zero-byte regular files,
                // so connect() will not delete it.
                empty_origin = true;
                empty_journal = true;
            } else {
                let mut header = [0; 28];
                File::open(&journal_path)
                    .and_then(|mut file| file.read_exact(&mut header))
                    .map_err(|_| Failure::DatabaseInvalid)?;
                let hot = header[..8] == [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
                let cold = header[..8] == [0; 8];
                let sector =
                    u32::from_be_bytes(header[20..24].try_into().expect("fixed journal header"));
                let page =
                    u32::from_be_bytes(header[24..28].try_into().expect("fixed journal header"));
                let valid_empty_header = header[16..20] == [0; 4]
                    && header[8..12] == [0; 4]
                    && (512..=65536).contains(&sector)
                    && sector.is_power_of_two()
                    && page == 4096;
                if length == 0 && cold {
                    empty_origin = valid_empty_header && journal_length == u64::from(sector);
                    if !empty_origin {
                        return Err(Failure::DatabaseInvalid);
                    }
                } else {
                    if length < 4096 && !hot {
                        return Err(Failure::DatabaseInvalid);
                    }
                    if hot && valid_empty_header {
                        // An empty-origin journal contains only its synced header, optionally followed
                        // by a cold header prepared for another cache spill (no page records).
                        empty_origin = journal_length == u64::from(sector);
                        if journal_length == 2 * u64::from(sector) {
                            let mut next = [0; 8];
                            File::open(&journal_path)
                                .and_then(|mut file| {
                                    file.seek(SeekFrom::Start(u64::from(sector)))?;
                                    file.read_exact(&mut next)
                                })
                                .map_err(|_| Failure::DatabaseInvalid)?;
                            empty_origin = next == [0; 8];
                        }
                    }
                    if hot && header[16..20] == [0; 4] && !empty_origin {
                        return Err(Failure::DatabaseInvalid);
                    }
                }
            }
        }
        if length != 0 {
            if length >= 4096 || !journal {
                verify_file(&stage)?;
            } else {
                // A hot rollback journal can restore an interrupted first page. Never admit a plaintext header.
                let mut header = [0; 16];
                let mut file = File::open(&stage).map_err(|_| Failure::DatabaseInvalid)?;
                let read = file
                    .read(&mut header)
                    .map_err(|_| Failure::DatabaseInvalid)?;
                if read == header.len() && &header == b"SQLite format 3\0" {
                    return Err(Failure::DatabaseInvalid);
                }
            }
        }
        let mut db = connect(&stage, &key)?;
        let recovered_length = fs::metadata(&stage)
            .map_err(|_| Failure::StorageUnavailable)?
            .len();
        if recovered_length != 0 {
            verify_file(&stage)?;
        } else if (length != 0 || journal) && !empty_origin {
            return Err(Failure::DatabaseInvalid);
        } else if exists(&journal_path)? {
            let still_empty = empty_journal
                && fs::symlink_metadata(&journal_path)
                    .map(|metadata| metadata.is_file() && metadata.len() == 0)
                    .unwrap_or(false);
            if !still_empty {
                return Err(Failure::DatabaseInvalid);
            }
        }
        match schema(&db)? {
            0 => migrations::run_fresh(&mut db, &migrations::PRODUCTION_PLAN)?,
            SCHEMA_VERSION => (),
            _ => return Err(Failure::SchemaUnsupported),
        }
        validate_schema(&db)?;
        let count: u32 = db
            .query_row("SELECT count(*) FROM database_metadata", [], |row| {
                row.get(0)
            })
            .map_err(|_| Failure::DatabaseInvalid)?;
        if count == 0 {
            let audit_count: u32 = db
                .query_row("SELECT count(*) FROM audit_events WHERE operation != 'database_setup' OR outcome != 'failure'", [], |row| row.get(0))
                .map_err(|_| Failure::DatabaseInvalid)?;
            if audit_count != 0 {
                return Err(Failure::DatabaseInvalid);
            }
            let (recovery, recipient) = generate().inspect_err(|_| {
                let _ = audit(&db, "database_setup", "failure");
            })?;
            let tx = db.transaction().map_err(|_| Failure::OperationFailed)?;
            tx.execute(
                "INSERT INTO database_metadata VALUES (1,?,?,?,'sqlcipher-4',?,?,?,0)",
                rusqlite::params![
                    hex(random_key()?.as_slice()),
                    hex(random_key()?.as_slice()),
                    hex(random_key()?.as_slice()),
                    recovery::FORMAT,
                    recovery.as_slice(),
                    recipient
                ],
            )
            .map_err(|_| Failure::OperationFailed)?;
            audit(&tx, "key_create", "success")?;
            audit(&tx, "database_setup", "pending_confirmation")?;
            tx.commit().map_err(|_| Failure::OperationFailed)?;
        }
        if !matches!(Self::connection_status(&db)?, Status::ConfirmationRequired) {
            return Err(Failure::DatabaseInvalid);
        }
        Self::verify_recovery_binding(&db)?;
        quick_check(&db)?;
        drop(db);
        verify_file(&stage)?;
        if exists(&self.directory.join("initializing.db-journal"))? {
            return Err(Failure::DatabaseInvalid);
        }
        if connect(&stage, &*random_key()?).is_ok() {
            return Err(Failure::EncryptionUnavailable);
        }
        fault_point!("init_before_publish");
        publish_file(&stage, &final_path)?;
        sync_directory(&self.directory)?;
        fault_point!("init_after_publish");
        self.open()
    }

    pub fn recovery_key(&mut self) -> Result<Zeroizing<String>> {
        if !matches!(self.status_result()?, Status::ConfirmationRequired) {
            if let Some(db) = &self.connection {
                audit(db, "recovery_key_setup_display", "rejected")?;
            }
            return Err(Failure::OperationFailed);
        }
        let db = self.connection.as_ref().ok_or(Failure::DatabaseMissing)?;
        let key = Zeroizing::new(
            db.query_row(
                "SELECT recovery_key FROM database_metadata WHERE singleton=1 AND recovery_saved=0",
                [],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .map_err(|_| Failure::OperationFailed)?,
        );
        audit(db, "recovery_key_setup_display", "success")?;
        std::str::from_utf8(&key)
            .map(|value| Zeroizing::new(value.to_owned()))
            .map_err(|_| Failure::DatabaseInvalid)
    }

    /// Records a request to show the saved key again without ever returning, logging, or exposing the key.
    pub fn request_recovery_key_redisplay(&mut self) -> Result<RecoveryKeyRedisplay> {
        let ready = matches!(self.status_result()?, Status::Ready { .. });
        if let Some(db) = &self.connection {
            let outcome = if ready { "unavailable" } else { "rejected" };
            audit(db, "recovery_key_redisplay", outcome)?;
        }
        if !ready {
            return Err(Failure::OperationFailed);
        }
        Ok(RecoveryKeyRedisplay::VerificationUnavailable)
    }

    pub fn confirm(&mut self, saved: bool) -> Result<()> {
        if !matches!(self.status_result()?, Status::ConfirmationRequired) {
            if let Some(db) = &self.connection {
                audit(db, "recovery_key_confirmation", "rejected")?;
            }
            return Err(Failure::OperationFailed);
        }
        let db = self.connection.as_mut().ok_or(Failure::DatabaseMissing)?;
        let displayed: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM audit_events WHERE operation='recovery_key_setup_display' AND outcome='success')", [], |row| row.get(0)).map_err(|_| Failure::OperationFailed)?;
        if !saved || !displayed {
            audit(db, "recovery_key_confirmation", "rejected")?;
            return Err(Failure::OperationFailed);
        }
        let tx = db.transaction().map_err(|_| Failure::OperationFailed)?;
        tx.execute(
            "UPDATE database_metadata SET recovery_saved=1 WHERE singleton=1 AND recovery_saved=0",
            [],
        )
        .map_err(|_| Failure::OperationFailed)?;
        audit(&tx, "recovery_key_confirmation", "success")?;
        tx.commit().map_err(|_| Failure::OperationFailed)
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn default_backup_directory(&self) -> PathBuf {
        self.directory
            .parent()
            .unwrap_or(&self.directory)
            .join("backups")
    }

    pub fn acquire_maintenance_guard(&self) -> Result<MaintenanceGuard> {
        self.maintenance_busy
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| MaintenanceGuard(Arc::clone(&self.maintenance_busy)))
            .map_err(|_| Failure::BackupInProgress)
    }

    pub fn set_automatic_backup_target(
        &mut self,
        target: Option<&Path>,
    ) -> Result<backup::BackupTargetInfo> {
        if !matches!(self.status_result()?, Status::Ready { .. }) {
            return Err(Failure::OperationFailed);
        }
        let default_target = self.default_backup_directory();
        match target {
            Some(path) => {
                let info = backup::inspect_target(&self.directory, path)?;
                if !info.writable {
                    return Err(Failure::BackupTargetUnavailable);
                }
                backup::save_settings(
                    &self.directory,
                    &backup::BackupSettings {
                        automatic_target: Some(info.path.clone()),
                    },
                )?;
                Ok(info)
            }
            None => {
                backup::save_settings(
                    &self.directory,
                    &backup::BackupSettings {
                        automatic_target: None,
                    },
                )?;
                let resolved = backup::resolve_target(&self.directory, &default_target, None)?;
                backup::inspect_target(&self.directory, &resolved)
            }
        }
    }

    pub fn backup_status(&mut self, default_target: &Path) -> Result<backup::BackupStatus> {
        if !matches!(self.status_result()?, Status::Ready { .. }) {
            return Err(Failure::OperationFailed);
        }
        let db = self.connection.as_ref().ok_or(Failure::DatabaseMissing)?;
        backup::read_status(db, &self.directory, default_target)
    }

    fn create_backup_on_connection(
        &self,
        db: &Connection,
        target: Option<&Path>,
        kind: backup::BackupKind,
        record_audit: bool,
        mut on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<backup::BackupRecord> {
        let default_target = self.default_backup_directory();
        let result = match target {
            Some(path) => Ok(path.to_path_buf()),
            None => backup::resolve_target(&self.directory, &default_target, None)
                .inspect_err(|_| on_progress(backup::BackupStage::Failed)),
        }
        .and_then(|target| backup::create(db, &self.directory, &target, kind, on_progress));
        if record_audit {
            let outcome = if result.is_ok() { "success" } else { "failure" };
            let _ = audit(db, kind.audit_operation(), outcome);
        }
        result
    }

    fn create_backup_unlocked(
        &mut self,
        target: Option<&Path>,
        kind: backup::BackupKind,
        on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<backup::BackupRecord> {
        if !matches!(self.status_result()?, Status::Ready { .. }) {
            return Err(Failure::OperationFailed);
        }
        let db = self.connection.as_ref().ok_or(Failure::DatabaseMissing)?;
        self.create_backup_on_connection(db, target, kind, true, on_progress)
    }

    /// `None` selects the default local folder. Resolution failures are audited like any other.
    pub fn create_backup(
        &mut self,
        target: Option<&Path>,
        kind: backup::BackupKind,
        on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<backup::BackupRecord> {
        let _guard = self.acquire_maintenance_guard()?;
        self.create_backup_unlocked(target, kind, on_progress)
    }

    /// Runs a daily automatic Backup if none has succeeded on the current local calendar day.
    /// Uses the configured automatic destination with no silent fallback to default.
    /// Prunes older automatic copies only after the new Backup succeeds and is verified.
    pub fn run_automatic_backup_if_due(
        &mut self,
        on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<Option<backup::BackupRecord>> {
        let _guard = self.acquire_maintenance_guard()?;
        if !matches!(self.status_result()?, Status::Ready { .. }) {
            return Ok(None);
        }
        let today = {
            let db = self.connection.as_ref().ok_or(Failure::DatabaseMissing)?;
            backup::local_today(db)?
        };
        self.run_automatic_backup_inner(None, &today, on_progress)
    }

    #[cfg(test)]
    pub(crate) fn run_automatic_backup_at(
        &mut self,
        target_override: Option<&Path>,
        now_local_date: &str,
        on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<Option<backup::BackupRecord>> {
        let _guard = self.acquire_maintenance_guard()?;
        if !matches!(self.status_result()?, Status::Ready { .. }) {
            return Ok(None);
        }
        self.run_automatic_backup_inner(target_override, now_local_date, on_progress)
    }

    fn run_automatic_backup_inner(
        &mut self,
        target_override: Option<&Path>,
        now_local_date: &str,
        mut on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<Option<backup::BackupRecord>> {
        let (last_auto_date, database_id) = {
            let db = self.connection.as_ref().ok_or(Failure::DatabaseMissing)?;
            (
                backup::last_automatic_success(db)?.map(|(_, date)| date),
                backup::stored_database_id(db)?,
            )
        };
        if backup::evaluate_automatic_schedule(now_local_date, last_auto_date.as_deref())
            == backup::AutomaticScheduleState::CompletedToday
        {
            return Ok(None);
        }

        let configured = match target_override {
            Some(path) => Some(path.to_path_buf()),
            None => match backup::load_settings(&self.directory) {
                Ok(settings) => settings.automatic_target.map(PathBuf::from),
                Err(error) => {
                    on_progress(backup::BackupStage::Failed);
                    if let Some(db) = self.connection.as_ref() {
                        let _ = audit(
                            db,
                            backup::BackupKind::Automatic.audit_operation(),
                            "failure",
                        );
                    }
                    return Err(error);
                }
            },
        };
        let default_target = self.default_backup_directory();
        let target_result = match configured {
            Some(path) => backup::inspect_target(&self.directory, &path).and_then(|info| {
                if info.writable {
                    Ok(PathBuf::from(info.path))
                } else {
                    Err(Failure::BackupTargetUnavailable)
                }
            }),
            None => backup::resolve_target(&self.directory, &default_target, None),
        };
        let target = match target_result {
            Ok(path) => path,
            Err(error) => {
                on_progress(backup::BackupStage::Failed);
                if let Some(db) = self.connection.as_ref() {
                    let _ = audit(
                        db,
                        backup::BackupKind::Automatic.audit_operation(),
                        "failure",
                    );
                }
                return Err(error);
            }
        };

        let record =
            self.create_backup_unlocked(Some(&target), backup::BackupKind::Automatic, on_progress)?;
        // Prune older automatic backups strictly after the new backup succeeded and was verified.
        if let Err(error) = backup::prune_automatic_backups(
            &target,
            &database_id,
            backup::AUTOMATIC_RETENTION_COUNT,
            Some(&record.file_name),
        ) {
            eprintln!("automatic backup pruning failed (reason={error:?})");
        }
        Ok(Some(record))
    }

    pub fn create_manual_backup(
        &mut self,
        target: Option<&Path>,
        on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<backup::BackupRecord> {
        self.create_backup(target, backup::BackupKind::Manual, on_progress)
    }

    #[cfg(test)]
    pub fn create_safety_backup(
        &mut self,
        target_dir: &Path,
        on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<backup::BackupRecord> {
        self.create_backup(Some(target_dir), backup::BackupKind::Safety, on_progress)
    }
}

#[cfg(all(test, any(target_os = "macos", windows)))]
mod tests {
    use super::*;
    struct Scratch(tempfile::TempDir);
    impl Scratch {
        fn new() -> Self {
            Self(tempfile::tempdir().unwrap())
        }
        fn path(&self) -> PathBuf {
            self.0.path().canonicalize().unwrap()
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            keys::remove(&self.path());
        }
    }

    #[test]
    fn setup_confirmation_restart_and_encryption() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::SetupRequired));
        db.initialize().unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(db.confirm(false).is_err());
        assert!(db.confirm(true).is_err());
        let recovery = db.recovery_key().unwrap();
        assert_eq!(recovery.len(), 77);
        assert!(!fs::read(path.join(DATABASE))
            .unwrap()
            .starts_with(b"SQLite format 3\0"));
        assert!(Database::acquire(&path).is_err());
        drop(db);
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(*db.recovery_key().unwrap() == *recovery);
        db.confirm(true).unwrap();
        let Status::Ready { database_id, .. } = db.status() else {
            panic!("not ready")
        };
        assert!(db.recovery_key().is_err());
        drop(db);
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::Ready { database_id: id, .. } if id == database_id));
        let conn = db.connection.as_ref().unwrap();
        assert!(conn.execute("DELETE FROM audit_events", []).is_err());
        assert!(conn
            .execute("UPDATE audit_events SET outcome='changed'", [])
            .is_err());
        let audit_text: String = conn
            .query_row(
                "SELECT group_concat(operation || outcome || occurred_at) FROM audit_events",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(!audit_text.contains(recovery.as_str()));
        assert_eq!(
            conn.pragma_query_value(None, "foreign_keys", |row| row.get::<_, u32>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            conn.pragma_query_value(None, "synchronous", |row| row.get::<_, u32>(0))
                .unwrap(),
            2
        );
    }

    #[test]
    fn interrupted_key_storage_and_missing_key_are_fail_closed() {
        let scratch = Scratch::new();
        let path = scratch.path();
        File::create(path.join(STAGING)).unwrap();
        keys::store(&path, &random_key().unwrap()).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        drop(db);
        let before = fs::read(path.join(DATABASE)).unwrap();
        let mut denied = Database::acquire(&path).unwrap();
        assert_eq!(
            denied.open_with_key_store(|_| Err(Failure::KeyDenied)),
            Err(Failure::KeyDenied)
        );
        assert!(denied.connection.is_none());
        assert!(fs::read(path.join(DATABASE)).unwrap() == before);
        drop(denied);
        keys::remove(&path);
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::RecoveryRequired {
                reason: Failure::KeyMissing
            }
        ));
        assert!(db.initialize().is_err());
        assert!(fs::read(path.join(DATABASE)).unwrap() == before);
        drop(db);
        keys::store(&path, &random_key().unwrap()).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::RecoveryRequired {
                reason: Failure::DatabaseInvalid
            }
        ));
        assert!(fs::read(path.join(DATABASE)).unwrap() == before);
    }

    fn diagnostics(directory: &Path) -> Vec<String> {
        let text = fs::read_to_string(directory.join(DIAGNOSTICS_FILE)).unwrap_or_default();
        text.lines().map(str::to_owned).collect()
    }

    #[test]
    fn failed_ownership_is_logged_except_for_a_second_instance() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let owner = Database::acquire(&path).unwrap();
        assert!(matches!(
            Database::acquire(&path),
            Err(Failure::AlreadyOwned)
        ));
        assert!(!path.join(DIAGNOSTICS_FILE).exists());
        drop(owner);

        fs::remove_file(path.join("owner.lock")).unwrap();
        fs::create_dir(path.join("owner.lock")).unwrap();
        assert!(matches!(
            Database::acquire(&path),
            Err(Failure::StorageUnavailable)
        ));
        let log = fs::read_to_string(path.join(DIAGNOSTICS_FILE)).unwrap();
        assert!(
            log.ends_with(" event=database_acquire reason=StorageUnavailable\n"),
            "{log}"
        );
        assert_eq!(log.lines().count(), 1);

        // Logging that cannot work does not change the outcome.
        let not_a_directory = path.join("synthetic-file");
        fs::write(&not_a_directory, b"synthetic").unwrap();
        assert!(matches!(
            Database::acquire(&not_a_directory),
            Err(Failure::StorageUnavailable)
        ));
    }

    #[test]
    fn failures_without_an_open_database_are_persisted_without_secrets() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let database = path.join(DATABASE);
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::SetupRequired));
        db.initialize().unwrap();
        let recovery = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let Status::Ready { database_id, .. } = db.status() else {
            panic!("not ready")
        };
        drop(db);
        assert!(
            !path.join(DIAGNOSTICS_FILE).exists(),
            "logged without failure"
        );
        let key = keys::load(&path).unwrap();
        let bytes = fs::read(&database).unwrap();

        // Every failure that prevents an open, or happens without one, leaves one entry.
        let mut db = Database::acquire(&path).unwrap();
        assert!(db.open_with_key_store(|_| Err(Failure::KeyDenied)).is_err());
        assert!(db.open_with_key_store(|_| random_key()).is_err());
        fs::write(&database, &bytes[..1000]).unwrap();
        assert!(matches!(db.status(), Status::RecoveryRequired { .. }));
        let invalid = path.join("synthetic-invalid.age");
        fs::write(&invalid, b"not an archive").unwrap();
        assert!(db
            .restore_backup(&invalid, recovery.clone(), true, None)
            .is_err());
        fs::remove_file(&database).unwrap();
        assert!(matches!(db.status(), Status::RecoveryRequired { .. }));
        drop(db);

        let raw = fs::read_to_string(path.join(DIAGNOSTICS_FILE)).unwrap();
        let entries = diagnostics(&path);
        let bodies: Vec<&str> = entries
            .iter()
            .map(|entry| {
                let (at, body) = entry.split_once(' ').unwrap();
                assert!(at.len() == 24 && at.ends_with('Z'), "{entry}");
                body
            })
            .collect();
        assert_eq!(
            bodies,
            [
                "event=key_load reason=KeyDenied",
                "event=database_connect reason=DatabaseInvalid",
                "event=database_file reason=DatabaseInvalid",
                "event=restore reason=BackupVerificationFailed",
                "event=database_lookup reason=DatabaseMissing",
            ]
        );
        for secret in [
            recovery.as_str(),
            &hex(key.as_slice()),
            &database_id,
            path.to_str().unwrap(),
            "synthetic-invalid",
        ] {
            assert!(!raw.contains(secret));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = fs::metadata(path.join(DIAGNOSTICS_FILE)).unwrap();
            assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
        }

        // The version is recorded once it is known.
        fs::write(&database, &bytes).unwrap();
        let conn = connect(&database, &key).unwrap();
        conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(conn);
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::RecoveryRequired { .. }));
        assert!(diagnostics(&path).last().unwrap().ends_with(&format!(
            " event=schema_rejected reason=SchemaUnsupported schema_version={}",
            SCHEMA_VERSION + 1
        )));
    }

    #[test]
    fn diagnostics_stay_bounded_and_never_affect_setup_or_outcomes() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let log = path.join(DIAGNOSTICS_FILE);
        fs::write(&log, vec![b'x'; MAX_DIAGNOSTICS_BYTES as usize]).unwrap();
        log_diagnostic(&path, "synthetic", Failure::KeyMissing, None);
        assert_eq!(diagnostics(&path).len(), 1, "earlier entries were kept");
        for _ in 0..1500 {
            append_diagnostic(&log, &format!("{}\n", "y".repeat(99))).unwrap();
            assert!(fs::metadata(&log).unwrap().len() <= MAX_DIAGNOSTICS_BYTES);
        }

        // An existing log is not mistaken for shop data on first launch.
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::SetupRequired));

        // A log that cannot be written leaves the reported failure unchanged.
        fs::remove_file(&log).unwrap();
        fs::create_dir(&log).unwrap();
        db.initialize().unwrap();
        drop(db);
        keys::remove(&path);
        let mut db = Database::acquire(&path).unwrap();
        let missing_key = |db: &mut Database| {
            matches!(
                db.status(),
                Status::RecoveryRequired {
                    reason: Failure::KeyMissing
                }
            )
        };
        assert!(missing_key(&mut db));
        assert!(fs::read_dir(&log).unwrap().next().is_none());

        #[cfg(unix)]
        {
            fs::remove_dir(&log).unwrap();
            let outside = path.join("synthetic-outside");
            fs::write(&outside, b"untouched").unwrap();
            std::os::unix::fs::symlink(&outside, &log).unwrap();
            assert!(missing_key(&mut db));
            assert_eq!(fs::read(&outside).unwrap(), b"untouched");
        }
    }

    #[test]
    fn resumes_after_schema_creation_and_refuses_orphaned_database() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let stage = path.join(STAGING);
        File::create(&stage).unwrap();
        let key = random_key().unwrap();
        keys::store(&path, &key).unwrap();
        let mut conn = connect(&stage, &key).unwrap();
        migrations::run_fresh(&mut conn, &migrations::PRODUCTION_PLAN).unwrap();
        drop(conn);
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(db.confirm(true).is_err());
        assert!(db.recovery_key().is_ok());
        db.confirm(true).unwrap();
        drop(db);
        let scratch = Scratch::new();
        let path = scratch.path();
        let orphan = path.join("protected.db-wal");
        fs::write(&orphan, b"synthetic orphan").unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::RecoveryRequired {
                reason: Failure::DatabaseMissing
            }
        ));
        assert!(db.initialize().is_err());
        assert!(!path.join(DATABASE).exists());
        assert!(fs::read(&orphan).unwrap() == b"synthetic orphan");
    }

    #[cfg(windows)]
    #[test]
    fn partial_dpapi_pending_blob_is_retried_before_any_database_data() {
        let scratch = Scratch::new();
        let path = scratch.path();
        File::create(path.join(STAGING)).unwrap();
        fs::write(
            path.join("protected-key.pending"),
            b"truncated synthetic ciphertext",
        )
        .unwrap();
        let mut db = Database::acquire(&path).unwrap();
        db.initialize().unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(!path.join("protected-key.pending").exists());
    }

    #[test]
    fn open_audit_success_events_are_atomic() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE audit_events(operation TEXT CHECK(operation != 'database_open'), outcome TEXT);").unwrap();
        assert!(record_open(&mut conn).is_err());
        assert_eq!(
            conn.query_row("SELECT count(*) FROM audit_events", [], |row| row
                .get::<_, u32>(0))
                .unwrap(),
            0
        );
    }

    #[test]
    #[ignore = "invoked only by the isolated interruption test"]
    fn hot_journal_probe() {
        let directory = PathBuf::from(std::env::var_os("DUKKANA_TEST_JOURNAL_DIRECTORY").unwrap());
        let key = keys::load(&directory).unwrap();
        let db = connect(&directory.join(STAGING), &key).unwrap();
        db.pragma_update(None, "cache_size", 1).unwrap();
        db.execute_batch("BEGIN IMMEDIATE; CREATE TABLE synthetic(value BLOB); INSERT INTO synthetic VALUES (zeroblob(1048576));").unwrap();
        // Abrupt process exit without running Connection::drop leaves the real rollback journal.
        std::process::exit(0);
    }

    #[test]
    fn hot_journal_rolls_back_uncommitted_initial_schema_to_empty() {
        let scratch = Scratch::new();
        let path = scratch.path();
        File::create(path.join(STAGING)).unwrap();
        let key = random_key().unwrap();
        keys::store(&path, &key).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "database::tests::hot_journal_probe"])
            .env("DUKKANA_TEST_JOURNAL_DIRECTORY", &path)
            .status()
            .unwrap();
        assert!(status.success());
        let journal = fs::read(path.join("initializing.db-journal")).unwrap();
        assert_eq!(
            &journal[..8],
            &[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]
        );
        assert_eq!(&journal[16..20], &[0, 0, 0, 0]);
        assert_eq!(&journal[8..12], &[0, 0, 0, 0]);
        assert_eq!(
            u32::from_be_bytes(journal[24..28].try_into().unwrap()),
            4096
        );
        let stage_before = fs::read(path.join(STAGING)).unwrap();
        assert!(!stage_before.is_empty());
        let journal_path = path.join("initializing.db-journal");
        let mut malformed = journal.clone();
        malformed.push(1);
        fs::write(&journal_path, &malformed).unwrap();
        let mut rejected = Database::acquire(&path).unwrap();
        assert!(matches!(rejected.status(), Status::RecoveryRequired { .. }));
        assert!(fs::read(path.join(STAGING)).unwrap() == stage_before);
        assert!(fs::read(&journal_path).unwrap() == malformed);
        drop(rejected);
        fs::write(&journal_path, journal).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(*keys::load(&path).unwrap() == *key);
    }

    #[test]
    fn cold_and_empty_journals_recover_only_zero_byte_stage() {
        let mut valid_cold = vec![0u8; 512];
        valid_cold[12..16].copy_from_slice(&0x1234_5678u32.to_be_bytes());
        valid_cold[20..24].copy_from_slice(&512u32.to_be_bytes());
        valid_cold[24..28].copy_from_slice(&4096u32.to_be_bytes());

        // Valid cold empty-origin journal recovers using the same operating key.
        let scratch = Scratch::new();
        let path = scratch.path();
        File::create(path.join(STAGING)).unwrap();
        let journal_path = path.join("initializing.db-journal");
        fs::write(&journal_path, &valid_cold).unwrap();
        let key = random_key().unwrap();
        keys::store(&path, &key).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(!journal_path.exists());
        assert!(*keys::load(&path).unwrap() == *key);

        // Zero-byte pre-header journal recovers using the same operating key.
        let scratch = Scratch::new();
        let path = scratch.path();
        File::create(path.join(STAGING)).unwrap();
        let journal_path = path.join("initializing.db-journal");
        fs::write(&journal_path, []).unwrap();
        let key = random_key().unwrap();
        keys::store(&path, &key).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(!journal_path.exists());
        assert!(*keys::load(&path).unwrap() == *key);

        // Malformed cold journals (extra byte, non-zero page count, wrong page size) are rejected and preserved.
        let mut extra_byte = valid_cold.clone();
        extra_byte.push(0);
        let mut nonzero_count = valid_cold.clone();
        nonzero_count[8..12].copy_from_slice(&1u32.to_be_bytes());
        let mut wrong_page = valid_cold.clone();
        wrong_page[24..28].copy_from_slice(&1024u32.to_be_bytes());
        for bad in [extra_byte, nonzero_count, wrong_page] {
            let scratch = Scratch::new();
            let path = scratch.path();
            File::create(path.join(STAGING)).unwrap();
            let journal_path = path.join("initializing.db-journal");
            fs::write(&journal_path, &bad).unwrap();
            keys::store(&path, &random_key().unwrap()).unwrap();
            let mut db = Database::acquire(&path).unwrap();
            assert!(matches!(db.status(), Status::RecoveryRequired { .. }));
            assert!(fs::read(path.join(STAGING)).unwrap().is_empty());
            assert!(fs::read(&journal_path).unwrap() == bad);
        }

        // Valid cold journal on a non-empty short stage is rejected and preserved.
        let scratch = Scratch::new();
        let path = scratch.path();
        let partial = b"synthetic partial";
        fs::write(path.join(STAGING), partial).unwrap();
        let journal_path = path.join("initializing.db-journal");
        fs::write(&journal_path, &valid_cold).unwrap();
        keys::store(&path, &random_key().unwrap()).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::RecoveryRequired { .. }));
        assert!(fs::read(path.join(STAGING)).unwrap() == partial);
        assert!(fs::read(&journal_path).unwrap() == valid_cold);
    }

    #[test]
    fn stage_publication_resumes_only_an_empty_pending_file() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let pending = path.join("initializing.pending");
        fs::write(&pending, b"synthetic unexpected data").unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert_eq!(db.initialize(), Err(Failure::DatabaseInvalid));
        assert_eq!(fs::read(&pending).unwrap(), b"synthetic unexpected data");
        assert!(matches!(keys::load(&path), Err(Failure::KeyMissing)));
        fs::write(&pending, b"").unwrap();
        db.initialize().unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(!pending.exists());
    }

    #[test]
    fn short_initialization_file_with_invalid_journal_is_preserved() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let partial = b"synthetic partial";
        let stage = path.join(STAGING);
        let journal = path.join("initializing.db-journal");
        fs::write(&stage, partial).unwrap();
        fs::write(&journal, b"invalid journal").unwrap();
        keys::store(&path, &random_key().unwrap()).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(db.status(), Status::RecoveryRequired { .. }));
        assert!(fs::read(stage).unwrap() == partial);
        assert!(fs::read(journal).unwrap() == b"invalid journal");
    }

    #[test]
    fn missing_helper_is_recoverable_without_replacing_operating_key() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let mut db = Database::acquire(&path).unwrap();
        assert_eq!(
            db.initialize_with_recovery(|| Err(Failure::RecoveryHelperUnavailable)),
            Err(Failure::RecoveryHelperUnavailable)
        );
        assert!(!path.join(DATABASE).exists());
        let original_key = keys::load(&path).unwrap();
        drop(db);
        let mut db = Database::acquire(&path).unwrap();
        db.initialize().unwrap();
        assert!(matches!(db.status(), Status::ConfirmationRequired));
        assert!(*keys::load(&path).unwrap() == *original_key);
    }

    #[test]
    fn rejects_same_version_schema_and_metadata_corruption() {
        for mutation in [
            "DROP TRIGGER audit_no_delete",
            "ALTER TABLE database_metadata DROP COLUMN database_key_id",
            "UPDATE database_metadata SET database_key_id='invalid'",
            "UPDATE database_metadata SET recovery_key_id=database_id",
            "UPDATE database_metadata SET recovery_saved=2",
        ] {
            let scratch = Scratch::new();
            let path = scratch.path();
            let mut db = Database::acquire(&path).unwrap();
            db.initialize().unwrap();
            db.recovery_key().unwrap();
            db.confirm(true).unwrap();
            let conn = db.connection.as_ref().unwrap();
            conn.pragma_update(None, "ignore_check_constraints", true)
                .unwrap();
            conn.execute_batch(mutation).unwrap();
            drop(db);
            let mut db = Database::acquire(&path).unwrap();
            assert!(
                matches!(db.status(), Status::RecoveryRequired { .. }),
                "accepted {mutation}"
            );
            assert!(db.connection.is_none());
        }
    }

    #[test]
    fn rejects_valid_but_unbound_recovery_recipient_before_ready() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let mut db = Database::acquire(&path).unwrap();
        db.initialize().unwrap();
        db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let (_, other_recipient) = recovery::generate().unwrap();
        assert!(recovery::recipient_valid(&other_recipient));
        db.connection
            .as_ref()
            .unwrap()
            .execute(
                "UPDATE database_metadata SET recovery_recipient=?1",
                [&other_recipient],
            )
            .unwrap();
        drop(db);
        let mut reopened = Database::acquire(&path).unwrap();
        assert!(matches!(reopened.status(), Status::RecoveryRequired { .. }));
        assert!(reopened.connection.is_none());
    }

    #[test]
    fn defers_recovery_key_redisplay_without_exposing_the_key() {
        fn outcomes(db: &Database) -> Vec<String> {
            db.connection
                .as_ref()
                .unwrap()
                .prepare(
                    "SELECT outcome FROM audit_events WHERE operation='recovery_key_redisplay' ORDER BY id",
                )
                .unwrap()
                .query_map([], |row| row.get(0))
                .unwrap()
                .collect::<std::result::Result<_, _>>()
                .unwrap()
        }
        let scratch = Scratch::new();
        let path = scratch.path();
        let mut db = Database::acquire(&path).unwrap();
        assert!(db.request_recovery_key_redisplay().is_err());
        assert!(matches!(db.status(), Status::SetupRequired));
        db.initialize().unwrap();
        assert!(db.request_recovery_key_redisplay().is_err());
        let recovery = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        drop(db);

        let mut db = Database::acquire(&path).unwrap();
        for _ in 0..2 {
            let reply = db.request_recovery_key_redisplay().unwrap();
            assert_eq!(
                serde_json::to_value(reply).unwrap(),
                serde_json::json!("verification_unavailable")
            );
        }
        assert!(db.recovery_key().is_err());
        assert_eq!(outcomes(&db), ["rejected", "unavailable", "unavailable"]);
        let conn = db.connection.as_ref().unwrap();
        let leaked: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM audit_events WHERE instr(operation || outcome || coalesce(actor,''), ?))",
                [recovery.as_str()],
                |row| row.get(0),
            )
            .unwrap();
        assert!(!leaked);

        // An attempt that cannot be audited fails with a secret-free reason.
        conn.pragma_update(None, "query_only", true).unwrap();
        assert_eq!(
            db.request_recovery_key_redisplay(),
            Err(Failure::OperationFailed)
        );
        drop(db);
        keys::remove(&path);
        let mut db = Database::acquire(&path).unwrap();
        assert_eq!(
            db.request_recovery_key_redisplay(),
            Err(Failure::KeyMissing)
        );
    }
    #[test]
    fn refuses_orphaned_initialization_sidecars_even_without_key() {
        for name in [
            "initializing.db-journal",
            "initializing.db-wal",
            "initializing.db-shm",
        ] {
            let scratch = Scratch::new();
            let path = scratch.path();
            let sidecar = path.join(name);
            fs::write(&sidecar, b"synthetic sidecar").unwrap();
            let mut db = Database::acquire(&path).unwrap();
            assert!(
                matches!(db.status(), Status::RecoveryRequired { .. }),
                "accepted {name}"
            );
            assert!(db.initialize().is_err());
            assert!(fs::read(&sidecar).unwrap() == b"synthetic sidecar");
            assert!(!path.join(STAGING).exists());
            assert!(!path.join(DATABASE).exists());
        }
    }

    #[test]
    fn rejects_plaintext_and_newer_schema() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let database = path.join(DATABASE);
        let conn = Connection::open(&database).unwrap();
        conn.execute("CREATE TABLE fixture(value TEXT)", [])
            .unwrap();
        drop(conn);
        let before = fs::read(&database).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::RecoveryRequired {
                reason: Failure::DatabaseInvalid
            }
        ));
        assert!(fs::read(&database).unwrap() == before);
        drop(db);
        let scratch = Scratch::new();
        let path = scratch.path();
        let mut db = Database::acquire(&path).unwrap();
        db.initialize().unwrap();
        db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        db.connection
            .as_ref()
            .unwrap()
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(db);
        let before_newer = fs::read(path.join(DATABASE)).unwrap();
        let key_before = keys::load(&path).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::RecoveryRequired {
                reason: Failure::SchemaUnsupported
            }
        ));
        assert!(db.connection.is_none());
        assert_eq!(fs::read(path.join(DATABASE)).unwrap(), before_newer);
        assert_eq!(*keys::load(&path).unwrap(), *key_before);
        drop(db);
        // Existing protected database with user_version = 0 is also refused unmodified.
        let scratch = Scratch::new();
        let path = scratch.path();
        let key = random_key().unwrap();
        keys::store(&path, &key).unwrap();
        let conn = connect(&path.join(DATABASE), &key).unwrap_or_else(|_| {
            let db = Connection::open(path.join(DATABASE)).unwrap();
            db.key(None::<&str>, *key, false).unwrap();
            db.execute_batch("CREATE TABLE stub(id INTEGER PRIMARY KEY);")
                .unwrap();
            db
        });
        assert_eq!(schema(&conn).unwrap(), 0);
        drop(conn);
        let before_zero = fs::read(path.join(DATABASE)).unwrap();
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::RecoveryRequired {
                reason: Failure::SchemaUnsupported
            }
        ));
        assert!(db.connection.is_none());
        assert_eq!(fs::read(path.join(DATABASE)).unwrap(), before_zero);
        assert_eq!(*keys::load(&path).unwrap(), *key);
    }

    #[test]
    fn upgrades_across_skipped_versions_with_verified_safety_backup() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let safety_dir = Scratch::new();
        let mut db = Database::acquire(&path).unwrap();
        db.initialize().unwrap();
        let recovery = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let Status::Ready {
            database_id,
            schema_version,
        } = db.status()
        else {
            panic!("not ready");
        };
        assert_eq!(schema_version, SCHEMA_VERSION);
        let key_before = keys::load(&path).unwrap();
        drop(db);

        let v2_step = "CREATE TABLE migration_probe (id INTEGER PRIMARY KEY, singleton_ref INTEGER NOT NULL REFERENCES database_metadata(singleton), label TEXT NOT NULL);\n\
            INSERT INTO migration_probe(id, singleton_ref, label) SELECT 1, singleton, 'from_v2' FROM database_metadata WHERE singleton = 1;";
        let v3_step =
            "ALTER TABLE migration_probe ADD COLUMN migrated_note TEXT NOT NULL DEFAULT 'v3';\n\
            UPDATE migration_probe SET migrated_note = 'skipped_v2_to_v3' WHERE id = 1;";
        let steps = [migrations::V1_SCHEMA_SQL, v2_step, v3_step];
        let v3_objects = [
            migrations::SCHEMA_OBJECTS[0],
            migrations::SCHEMA_OBJECTS[1],
            migrations::SCHEMA_OBJECTS[2],
            migrations::SCHEMA_OBJECTS[3],
            (
                "migration_probe",
                "table",
                "CREATE TABLE migration_probe (id INTEGER PRIMARY KEY, singleton_ref INTEGER NOT NULL REFERENCES database_metadata(singleton), label TEXT NOT NULL, migrated_note TEXT NOT NULL DEFAULT 'v3')",
            ),
        ];
        let plan = migrations::MigrationPlan {
            target_version: 3,
            min_supported_version: 1,
            steps: &steps,
            objects: &v3_objects,
            audit_objects: &migrations::SCHEMA_OBJECTS[1..],
        };

        let mut db = Database::acquire(&path).unwrap();
        db.open_with_key_store_and_plan(keys::load, &plan, Some(&safety_dir.path()))
            .unwrap();
        let conn = db.connection.as_ref().unwrap();
        assert_eq!(schema(conn).unwrap(), 3);
        let (label, note): (String, String) = conn
            .query_row(
                "SELECT label, migrated_note FROM migration_probe WHERE id=1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(label, "from_v2");
        assert_eq!(note, "skipped_v2_to_v3");
        // Verify audit trail records Safety Backup and migration success in UTC without secrets.
        let audit_rows: Vec<(String, String, String)> = conn
            .prepare("SELECT operation, outcome, occurred_at FROM audit_events")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        assert!(audit_rows
            .iter()
            .any(|(op, outcome, at)| op == "backup_safety"
                && outcome == "success"
                && at.ends_with('Z')));
        assert!(audit_rows
            .iter()
            .any(|(op, outcome, at)| op == "schema_migration"
                && outcome == "success"
                && at.ends_with('Z')));
        assert!(!audit_rows
            .iter()
            .any(|(op, outcome, at)| op.contains(recovery.as_str())
                || outcome.contains(recovery.as_str())
                || at.contains(recovery.as_str())));
        assert_eq!(*keys::load(&path).unwrap(), *key_before);
        // Verify Safety Backup archive is present, non-prunable, and decrypts to v1 snapshot.
        let entries: Vec<PathBuf> = fs::read_dir(safety_dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(entries.len(), 1);
        let file_name = entries[0].file_name().unwrap().to_str().unwrap();
        assert!(!backup::is_automatic_backup_filename(
            file_name,
            &database_id
        ));
        let verified = backup::verify_archive_file(
            &entries[0],
            recovery.as_bytes(),
            &path,
            Some(&database_id),
        )
        .unwrap();
        assert_eq!(verified.kind, backup::BackupKind::Safety);
        assert_eq!(verified.schema_version, 1);
        assert_eq!(verified.database_id, database_id);
    }

    #[test]
    fn safety_backup_failure_blocks_upgrade_and_preserves_prior_state() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let bad_target = scratch.path().join("not-a-directory");
        fs::write(&bad_target, b"synthetic blocker").unwrap();

        let mut db = Database::acquire(&path).unwrap();
        db.initialize().unwrap();
        let recovery = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let key_before = keys::load(&path).unwrap();
        drop(db);

        let steps = [
            migrations::V1_SCHEMA_SQL,
            "CREATE TABLE should_not_exist (id INTEGER PRIMARY KEY);",
        ];
        let v2_objects = [
            migrations::SCHEMA_OBJECTS[0],
            migrations::SCHEMA_OBJECTS[1],
            migrations::SCHEMA_OBJECTS[2],
            migrations::SCHEMA_OBJECTS[3],
            (
                "should_not_exist",
                "table",
                "CREATE TABLE should_not_exist (id INTEGER PRIMARY KEY)",
            ),
        ];
        let plan = migrations::MigrationPlan {
            target_version: 2,
            min_supported_version: 1,
            steps: &steps,
            objects: &v2_objects,
            audit_objects: &migrations::SCHEMA_OBJECTS[1..],
        };

        let mut db = Database::acquire(&path).unwrap();
        assert_eq!(
            db.open_with_key_store_and_plan(keys::load, &plan, Some(&bad_target)),
            Err(Failure::BackupTargetUnavailable)
        );
        assert!(db.connection.is_none());
        assert_eq!(*keys::load(&path).unwrap(), *key_before);
        drop(db);

        // Reopen with production v1 plan and confirm prior state and audit outcomes.
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::Ready {
                schema_version: 1,
                ..
            }
        ));
        let conn = db.connection.as_ref().unwrap();
        assert_eq!(schema(conn).unwrap(), 1);
        let table_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='should_not_exist')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(!table_exists);
        let audit_rows: Vec<(String, String, String)> = conn
            .prepare("SELECT operation, outcome, occurred_at FROM audit_events")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        assert!(audit_rows.iter().all(|(op, outcome, at)| at.ends_with('Z')
            && !op.contains(recovery.as_str())
            && !outcome.contains(recovery.as_str())
            && !at.contains(recovery.as_str())));
        assert!(audit_rows
            .iter()
            .any(|(op, outcome, _)| op == "schema_migration" && outcome == "blocked"));
        assert!(audit_rows
            .iter()
            .any(|(op, outcome, _)| op == "backup_safety" && outcome == "failure"));
    }

    #[test]
    fn failed_migration_rolls_back_skipped_versions_and_keeps_safety_backup() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let safety_dir = Scratch::new();

        let mut db = Database::acquire(&path).unwrap();
        db.initialize().unwrap();
        let recovery = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let Status::Ready { database_id, .. } = db.status() else {
            panic!("not ready");
        };
        let key_before = keys::load(&path).unwrap();
        drop(db);

        let steps = [
            migrations::V1_SCHEMA_SQL,
            "CREATE TABLE partial_step (id INTEGER PRIMARY KEY); INSERT INTO partial_step VALUES (1);",
            "INVALID SQL STATEMENT THAT MUST FAIL;",
        ];
        let v3_objects = [
            migrations::SCHEMA_OBJECTS[0],
            migrations::SCHEMA_OBJECTS[1],
            migrations::SCHEMA_OBJECTS[2],
            migrations::SCHEMA_OBJECTS[3],
            (
                "partial_step",
                "table",
                "CREATE TABLE partial_step (id INTEGER PRIMARY KEY)",
            ),
        ];
        let plan = migrations::MigrationPlan {
            target_version: 3,
            min_supported_version: 1,
            steps: &steps,
            objects: &v3_objects,
            audit_objects: &migrations::SCHEMA_OBJECTS[1..],
        };

        let mut db = Database::acquire(&path).unwrap();
        assert_eq!(
            db.open_with_key_store_and_plan(keys::load, &plan, Some(&safety_dir.path())),
            Err(Failure::MigrationFailed)
        );
        assert!(db.connection.is_none());
        assert_eq!(*keys::load(&path).unwrap(), *key_before);
        drop(db);

        // Safety Backup was created and verified before the migration attempted step 2/3.
        let entries: Vec<PathBuf> = fs::read_dir(safety_dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(entries.len(), 1);
        let verified = backup::verify_archive_file(
            &entries[0],
            recovery.as_bytes(),
            &path,
            Some(&database_id),
        )
        .unwrap();
        assert_eq!(verified.kind, backup::BackupKind::Safety);
        assert_eq!(verified.schema_version, 1);

        // Reopen with v1 plan: step 2 must be completely rolled back and failure audited.
        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::Ready {
                schema_version: 1,
                ..
            }
        ));
        let conn = db.connection.as_ref().unwrap();
        assert_eq!(schema(conn).unwrap(), 1);
        let partial_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='partial_step')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(!partial_exists);
        let audit_rows: Vec<(String, String, String)> = conn
            .prepare("SELECT operation, outcome, occurred_at FROM audit_events")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        assert!(audit_rows.iter().all(|(op, outcome, at)| at.ends_with('Z')
            && !op.contains(recovery.as_str())
            && !outcome.contains(recovery.as_str())
            && !at.contains(recovery.as_str())));
        assert!(audit_rows
            .iter()
            .any(|(op, outcome, _)| op == "schema_migration" && outcome == "failure"));
        assert!(audit_rows
            .iter()
            .any(|(op, outcome, _)| op == "backup_safety" && outcome == "success"));
    }

    #[test]
    fn foreign_key_check_failure_rolls_back_skipped_upgrade_and_keeps_safety_backup() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let safety_dir = Scratch::new();

        let mut db = Database::acquire(&path).unwrap();
        db.initialize().unwrap();
        let recovery = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let Status::Ready { database_id, .. } = db.status() else {
            panic!("not ready");
        };
        let key_before = keys::load(&path).unwrap();
        drop(db);

        let v2_step = "CREATE TABLE fk_parent (id INTEGER PRIMARY KEY);\n\
            CREATE TABLE fk_child (id INTEGER PRIMARY KEY);\n\
            INSERT INTO fk_child(id) SELECT singleton FROM database_metadata WHERE singleton = 1;";
        let v3_step = "ALTER TABLE fk_child ADD COLUMN parent_id INTEGER NOT NULL DEFAULT 999 REFERENCES fk_parent(id);";
        let steps = [migrations::V1_SCHEMA_SQL, v2_step, v3_step];
        let v3_objects = [
            migrations::SCHEMA_OBJECTS[0],
            migrations::SCHEMA_OBJECTS[1],
            migrations::SCHEMA_OBJECTS[2],
            migrations::SCHEMA_OBJECTS[3],
            (
                "fk_parent",
                "table",
                "CREATE TABLE fk_parent (id INTEGER PRIMARY KEY)",
            ),
            (
                "fk_child",
                "table",
                "CREATE TABLE fk_child (id INTEGER PRIMARY KEY, parent_id INTEGER NOT NULL DEFAULT 999 REFERENCES fk_parent(id))",
            ),
        ];
        let plan = migrations::MigrationPlan {
            target_version: 3,
            min_supported_version: 1,
            steps: &steps,
            objects: &v3_objects,
            audit_objects: &migrations::AUDIT_SCHEMA_OBJECTS,
        };

        let mut db = Database::acquire(&path).unwrap();
        assert_eq!(
            db.open_with_key_store_and_plan(keys::load, &plan, Some(&safety_dir.path())),
            Err(Failure::MigrationFailed)
        );
        assert!(db.connection.is_none());
        assert_eq!(*keys::load(&path).unwrap(), *key_before);
        drop(db);

        let entries: Vec<PathBuf> = fs::read_dir(safety_dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(entries.len(), 1);
        let verified = backup::verify_archive_file(
            &entries[0],
            recovery.as_bytes(),
            &path,
            Some(&database_id),
        )
        .unwrap();
        assert_eq!(verified.kind, backup::BackupKind::Safety);
        assert_eq!(verified.schema_version, 1);

        let mut db = Database::acquire(&path).unwrap();
        assert!(matches!(
            db.status(),
            Status::Ready {
                schema_version: 1,
                ..
            }
        ));
        let conn = db.connection.as_ref().unwrap();
        assert_eq!(schema(conn).unwrap(), 1);
        let fk_table_count: u32 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name IN ('fk_parent','fk_child')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(fk_table_count, 0);
        let audit_rows: Vec<(String, String, String)> = conn
            .prepare("SELECT operation, outcome, occurred_at FROM audit_events")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        assert!(audit_rows.iter().all(|(op, outcome, at)| at.ends_with('Z')
            && !op.contains(recovery.as_str())
            && !outcome.contains(recovery.as_str())
            && !at.contains(recovery.as_str())));
        assert!(audit_rows
            .iter()
            .any(|(op, outcome, _)| op == "schema_migration" && outcome == "failure"));
    }

    #[test]
    fn upgrade_uses_default_backup_directory_and_skips_damaged_audit_writes() {
        struct KeyGuard(PathBuf);
        impl Drop for KeyGuard {
            fn drop(&mut self) {
                keys::remove(&self.0);
            }
        }

        // Exercises safety_backup_target: None (default_backup_directory()).
        let base = Scratch::new();
        let db_dir = base.path().join("database");
        let _key_guard = KeyGuard(db_dir.clone());
        let mut db = Database::acquire(&db_dir).unwrap();
        db.initialize().unwrap();
        let recovery = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let Status::Ready { database_id, .. } = db.status() else {
            panic!("not ready");
        };
        let default_backups = db.default_backup_directory();
        drop(db);

        let v2_steps = [
            migrations::V1_SCHEMA_SQL,
            "CREATE TABLE default_dir_probe (id INTEGER PRIMARY KEY);",
        ];
        let v2_objects = [
            migrations::SCHEMA_OBJECTS[0],
            migrations::SCHEMA_OBJECTS[1],
            migrations::SCHEMA_OBJECTS[2],
            migrations::SCHEMA_OBJECTS[3],
            (
                "default_dir_probe",
                "table",
                "CREATE TABLE default_dir_probe (id INTEGER PRIMARY KEY)",
            ),
        ];
        let v2_plan = migrations::MigrationPlan {
            target_version: 2,
            min_supported_version: 1,
            steps: &v2_steps,
            objects: &v2_objects,
            audit_objects: &migrations::AUDIT_SCHEMA_OBJECTS,
        };

        let mut db = Database::acquire(&db_dir).unwrap();
        db.open_with_key_store_and_plan(keys::load, &v2_plan, None)
            .unwrap();
        assert_eq!(schema(db.connection.as_ref().unwrap()).unwrap(), 2);
        drop(db);

        let entries: Vec<PathBuf> = fs::read_dir(&default_backups)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(entries.len(), 1);
        let verified = backup::verify_archive_file(
            &entries[0],
            recovery.as_bytes(),
            &db_dir,
            Some(&database_id),
        )
        .unwrap();
        assert_eq!(verified.kind, backup::BackupKind::Safety);
        assert_eq!(verified.schema_version, 1);

        // Damaged pre-upgrade audit schema (missing trigger) must not panic or write audit rows.
        let damaged_scratch = Scratch::new();
        let damaged_path = damaged_scratch.path();
        let bad_target = damaged_scratch.path().join("not-a-directory");
        fs::write(&bad_target, b"synthetic blocker").unwrap();
        let mut db = Database::acquire(&damaged_path).unwrap();
        db.initialize().unwrap();
        db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let conn = db.connection.as_ref().unwrap();
        conn.execute_batch("DROP TRIGGER audit_no_delete").unwrap();
        let audit_count_before: u32 = conn
            .query_row("SELECT count(*) FROM audit_events", [], |row| row.get(0))
            .unwrap();
        drop(db);

        let mut db = Database::acquire(&damaged_path).unwrap();
        assert_eq!(
            db.open_with_key_store_and_plan(keys::load, &v2_plan, Some(&bad_target)),
            Err(Failure::BackupTargetUnavailable)
        );
        assert!(db.connection.is_none());
        drop(db);

        let key = keys::load(&damaged_path).unwrap();
        let raw_conn = connect(&damaged_path.join(DATABASE), &key).unwrap();
        let audit_count_after: u32 = raw_conn
            .query_row("SELECT count(*) FROM audit_events", [], |row| row.get(0))
            .unwrap();
        assert_eq!(audit_count_after, audit_count_before);
    }

    #[test]
    fn transactions_and_serialized_concurrent_access() {
        let scratch = Scratch::new();
        let mut db = Database::acquire(&scratch.path()).unwrap();
        db.initialize().unwrap();
        let conn = db.connection.as_mut().unwrap();
        conn.execute_batch("CREATE TEMP TABLE parent(id INTEGER PRIMARY KEY); CREATE TEMP TABLE child(parent INTEGER REFERENCES parent(id));").unwrap();
        let tx = conn.transaction().unwrap();
        tx.execute("INSERT INTO parent VALUES (1)", []).unwrap();
        assert!(tx.execute("INSERT INTO child VALUES (2)", []).is_err());
        drop(tx);
        assert_eq!(
            conn.query_row("SELECT count(*) FROM parent", [], |row| row
                .get::<_, u32>(0))
                .unwrap(),
            0
        );
        let db = std::sync::Mutex::new(db);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let db = db.lock().unwrap();
                    let conn = db.connection.as_ref().unwrap();
                    audit(conn, "synthetic_concurrent", "success").unwrap();
                    assert!(
                        conn.query_row("SELECT count(*) FROM audit_events", [], |row| row
                            .get::<_, u32>(0))
                            .unwrap()
                            > 0
                    );
                });
            }
        });
        let db = db.into_inner().unwrap();
        assert_eq!(
            db.connection
                .as_ref()
                .unwrap()
                .query_row(
                    "SELECT count(*) FROM audit_events WHERE operation='synthetic_concurrent'",
                    [],
                    |row| row.get::<_, u32>(0)
                )
                .unwrap(),
            4
        );
    }
}
