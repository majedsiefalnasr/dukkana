//! Portable encrypted backup creation and verification.
//!
//! Uses SQLCipher's `sqlcipher_export` for a consistent encrypted snapshot under
//! concurrent WAL writes, then wraps a versioned authenticated header, snapshot
//! key, and encrypted snapshot bytes inside an official Go `age` PQ container.
use super::{
    connect, hex, publish_file, quick_check, random_key, recovery, schema, sync_directory,
    valid_identity, validate_schema, verify_file, Failure, Key, Result, SCHEMA_VERSION,
};
use rusqlite::Connection;
use serde::Serialize;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

pub const FORMAT_MAGIC: &[u8; 8] = b"DUKBKP01";
pub const PAYLOAD_VERSION: u32 = 1;
pub const HEADER_SIZE: usize = 152;
pub const MAX_DATABASE_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_PAYLOAD_BYTES: u64 = MAX_DATABASE_BYTES + HEADER_SIZE as u64;
pub const MAX_ARCHIVE_BYTES: u64 = MAX_PAYLOAD_BYTES + 1024 * 1024;
const MIN_DATABASE_BYTES: u64 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupKind {
    Manual,
    Safety,
    Automatic,
}

impl BackupKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Safety => "safety",
            Self::Automatic => "automatic",
        }
    }

    pub fn audit_operation(self) -> &'static str {
        match self {
            Self::Manual => "backup_manual",
            Self::Safety => "backup_safety",
            Self::Automatic => "backup_automatic",
        }
    }

    pub fn from_audit_operation(operation: &str) -> Option<Self> {
        match operation {
            "backup_manual" => Some(Self::Manual),
            "backup_safety" => Some(Self::Safety),
            "backup_automatic" => Some(Self::Automatic),
            _ => None,
        }
    }

    pub fn to_byte(self) -> u8 {
        match self {
            Self::Manual => 1,
            Self::Safety => 2,
            Self::Automatic => 3,
        }
    }

    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::Manual),
            2 => Some(Self::Safety),
            3 => Some(Self::Automatic),
            _ => None,
        }
    }

    /// Automatic pruning (#36) MUST exclude manual and Safety Backups.
    #[allow(dead_code)]
    pub fn is_prunable(self) -> bool {
        matches!(self, Self::Automatic)
    }
}

/// Returns true only when `file_name` matches a prunable automatic Backup filename.
/// Manual and Safety Backups always return false.
#[allow(dead_code)]
pub fn is_automatic_backup_filename(file_name: &str) -> bool {
    file_name.starts_with("dukkana-backup-automatic-") && file_name.ends_with(".age")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupStage {
    Snapshotting,
    Encrypting,
    Writing,
    Verifying,
    Complete,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BackupTargetInfo {
    pub path: String,
    pub exists: bool,
    pub writable: bool,
    pub same_disk: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BackupRecord {
    pub path: PathBuf,
    pub file_name: String,
    pub kind: BackupKind,
    pub schema_version: u32,
    pub created_at: String,
    pub size_bytes: u64,
    pub same_disk: bool,
    pub verified: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BackupStatus {
    pub default_target: String,
    pub default_same_disk: bool,
    pub last_success_at: Option<String>,
    pub last_success_kind: Option<BackupKind>,
    pub last_attempt_at: Option<String>,
    pub last_attempt_outcome: Option<String>,
    pub last_attempt_kind: Option<BackupKind>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedBackupMetadata {
    pub payload_version: u32,
    pub schema_version: u32,
    pub kind: BackupKind,
    pub database_id: String,
    pub created_at: String,
    pub snapshot_len: u64,
}

struct StagingGuard(PathBuf);

impl StagingGuard {
    fn create(db_directory: &Path) -> Result<Self> {
        let mut suffix = [0u8; 8];
        getrandom::fill(&mut suffix).map_err(|_| Failure::OperationFailed)?;
        let path = db_directory.join(format!("backup-stage-{}", hex(&suffix)));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new()
                .mode(0o700)
                .create(&path)
                .map_err(|_| Failure::StorageUnavailable)?;
        }
        #[cfg(not(unix))]
        {
            fs::create_dir(&path).map_err(|_| Failure::StorageUnavailable)?;
        }
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for StagingGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct FileGuard(Option<PathBuf>);

impl FileGuard {
    fn new(path: PathBuf) -> Self {
        Self(Some(path))
    }

    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for FileGuard {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_file(path);
        }
    }
}

fn map_io_error(error: &std::io::Error) -> Failure {
    #[cfg(unix)]
    if error.raw_os_error() == Some(28) {
        // ENOSPC
        return Failure::BackupTargetFull;
    }
    #[cfg(windows)]
    if matches!(error.raw_os_error(), Some(39) | Some(112)) {
        // ERROR_HANDLE_DISK_FULL | ERROR_DISK_FULL
        return Failure::BackupTargetFull;
    }
    if error.kind() == std::io::ErrorKind::StorageFull {
        return Failure::BackupTargetFull;
    }
    Failure::BackupTargetUnavailable
}

fn open_private_new(path: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).map_err(|error| map_io_error(&error))
}

fn read_bounded(path: &Path, limit: u64, overflow: Failure) -> Result<Zeroizing<Vec<u8>>> {
    let mut bytes = Zeroizing::new(Vec::new());
    File::open(path)
        .map_err(|_| Failure::BackupVerificationFailed)?
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| Failure::BackupVerificationFailed)?;
    if bytes.len() as u64 > limit {
        return Err(overflow);
    }
    Ok(bytes)
}

fn is_same_disk(a: &Path, b: &Path) -> bool {
    let (Ok(meta_a), Ok(meta_b)) = (fs::metadata(a), fs::metadata(b)) else {
        // If we cannot prove they are separate, err on the side of warning the user.
        return true;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta_a.dev() == meta_b.dev()
    }
    #[cfg(windows)]
    {
        let _ = (meta_a, meta_b);
        match (a.canonicalize(), b.canonicalize()) {
            (Ok(ca), Ok(cb)) => ca.components().next() == cb.components().next(),
            _ => true,
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (meta_a, meta_b);
        true
    }
}

/// Validates a target directory without creating fallback directories or files.
pub fn inspect_target(db_directory: &Path, target_dir: &Path) -> Result<BackupTargetInfo> {
    if !target_dir.is_absolute() {
        return Err(Failure::BackupTargetUnavailable);
    }
    let metadata = fs::metadata(target_dir).map_err(|error| map_io_error(&error))?;
    if !metadata.is_dir() {
        return Err(Failure::BackupTargetUnavailable);
    }
    let canonical = target_dir
        .canonicalize()
        .map_err(|_| Failure::BackupTargetUnavailable)?;
    let same_disk = is_same_disk(db_directory, &canonical);
    let writable = probe_writable(&canonical).is_ok();
    Ok(BackupTargetInfo {
        path: canonical.to_string_lossy().into_owned(),
        exists: true,
        writable,
        same_disk,
    })
}

fn probe_writable(target_dir: &Path) -> Result<()> {
    let mut suffix = [0u8; 8];
    getrandom::fill(&mut suffix).map_err(|_| Failure::OperationFailed)?;
    let probe = target_dir.join(format!(".dukkana-probe-{}", hex(&suffix)));
    let file = open_private_new(&probe)?;
    drop(file);
    let _ = fs::remove_file(&probe);
    Ok(())
}

fn ensure_default_target(default_target: &Path) -> Result<PathBuf> {
    fs::create_dir_all(default_target).map_err(|error| map_io_error(&error))?;
    default_target
        .canonicalize()
        .map_err(|_| Failure::BackupTargetUnavailable)
}

fn utc_now(db: &Connection) -> Result<String> {
    db.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |row| {
        row.get::<_, String>(0)
    })
    .map_err(|_| Failure::OperationFailed)
}

fn timestamp_slug(utc: &str) -> String {
    // 2027-01-01T12:00:00.123Z -> 20270101T120000Z
    let filtered: String = utc
        .chars()
        .filter(|ch| ch.is_ascii_digit() || *ch == 'T')
        .take(15)
        .collect();
    format!("{filtered}Z")
}

fn encode_payload(
    schema_version: u32,
    kind: BackupKind,
    snapshot_key: &Key,
    database_id: &str,
    created_at: &str,
    snapshot_bytes: &[u8],
) -> Result<Zeroizing<Vec<u8>>> {
    if !valid_identity(database_id) || created_at.len() != 24 {
        return Err(Failure::OperationFailed);
    }
    let snapshot_len = snapshot_bytes.len() as u64;
    if !(MIN_DATABASE_BYTES..=MAX_DATABASE_BYTES).contains(&snapshot_len) {
        return Err(Failure::BackupTooLarge);
    }
    let total = HEADER_SIZE + snapshot_bytes.len();
    let mut payload = Zeroizing::new(Vec::with_capacity(total));
    payload.extend_from_slice(FORMAT_MAGIC);
    payload.extend_from_slice(&PAYLOAD_VERSION.to_le_bytes());
    payload.extend_from_slice(&schema_version.to_le_bytes());
    payload.push(kind.to_byte());
    payload.extend_from_slice(&[0u8; 7]);
    payload.extend_from_slice(&snapshot_len.to_le_bytes());
    payload.extend_from_slice(snapshot_key);
    payload.extend_from_slice(database_id.as_bytes());
    payload.extend_from_slice(created_at.as_bytes());
    debug_assert_eq!(payload.len(), HEADER_SIZE);
    payload.extend_from_slice(snapshot_bytes);
    Ok(payload)
}

struct DecodedHeader {
    payload_version: u32,
    schema_version: u32,
    kind: BackupKind,
    snapshot_key: Zeroizing<Key>,
    database_id: String,
    created_at: String,
    snapshot_len: u64,
}

fn decode_header(payload: &[u8]) -> Result<DecodedHeader> {
    if payload.len() < HEADER_SIZE {
        return Err(Failure::BackupVerificationFailed);
    }
    if &payload[0..8] != FORMAT_MAGIC {
        return Err(Failure::BackupVerificationFailed);
    }
    let payload_version = u32::from_le_bytes(
        payload[8..12]
            .try_into()
            .map_err(|_| Failure::BackupVerificationFailed)?,
    );
    if payload_version != PAYLOAD_VERSION {
        return Err(Failure::BackupVerificationFailed);
    }
    let schema_version = u32::from_le_bytes(
        payload[12..16]
            .try_into()
            .map_err(|_| Failure::BackupVerificationFailed)?,
    );
    if schema_version == 0 || schema_version > SCHEMA_VERSION {
        return Err(Failure::SchemaUnsupported);
    }
    let kind = BackupKind::from_byte(payload[16]).ok_or(Failure::BackupVerificationFailed)?;
    if payload[17..24] != [0u8; 7] {
        return Err(Failure::BackupVerificationFailed);
    }
    let snapshot_len = u64::from_le_bytes(
        payload[24..32]
            .try_into()
            .map_err(|_| Failure::BackupVerificationFailed)?,
    );
    if !(MIN_DATABASE_BYTES..=MAX_DATABASE_BYTES).contains(&snapshot_len) {
        return Err(Failure::BackupVerificationFailed);
    }
    if payload.len() as u64 != HEADER_SIZE as u64 + snapshot_len {
        return Err(Failure::BackupVerificationFailed);
    }
    let mut snapshot_key = Zeroizing::new([0u8; 32]);
    snapshot_key.copy_from_slice(&payload[32..64]);
    let database_id = std::str::from_utf8(&payload[64..128])
        .map_err(|_| Failure::BackupVerificationFailed)?
        .to_owned();
    if !valid_identity(&database_id) {
        return Err(Failure::BackupVerificationFailed);
    }
    let created_at = std::str::from_utf8(&payload[128..152])
        .map_err(|_| Failure::BackupVerificationFailed)?
        .to_owned();
    if !created_at.is_ascii() || !created_at.ends_with('Z') {
        return Err(Failure::BackupVerificationFailed);
    }
    Ok(DecodedHeader {
        payload_version,
        schema_version,
        kind,
        snapshot_key,
        database_id,
        created_at,
        snapshot_len,
    })
}

/// Export a consistent encrypted snapshot of `source` into `snapshot_path` using
/// `sqlcipher_export`, protected by `snapshot_key`.
/// Explicitly copies `user_version` because `sqlcipher_export` omits it.
pub(super) fn export_snapshot(
    source: &Connection,
    snapshot_path: &Path,
    snapshot_key: &Key,
) -> Result<u32> {
    let file = open_private_new(snapshot_path)?;
    file.sync_all().map_err(|error| map_io_error(&error))?;
    drop(file);

    let version = schema(source)?;
    let path_str = snapshot_path.to_str().ok_or(Failure::OperationFailed)?;
    source
        .execute(
            "ATTACH DATABASE ?1 AS dukkana_snapshot KEY ?2",
            rusqlite::params![path_str, snapshot_key.as_slice()],
        )
        .map_err(|_| Failure::OperationFailed)?;
    let export_result = source
        .query_row(
            "SELECT sqlcipher_export('dukkana_snapshot')",
            [],
            |_| Ok(()),
        )
        .and_then(|()| source.pragma_update(Some("dukkana_snapshot"), "user_version", version));
    let detach_result = source.execute_batch("DETACH DATABASE dukkana_snapshot");
    export_result
        .and(detach_result)
        .map_err(|_| Failure::OperationFailed)?;
    verify_file(snapshot_path)?;
    Ok(version)
}

/// Decrypts, parses, and fully verifies a Backup `.age` archive against `identity`.
/// Checks authentication through EOF, header/version/length, SQLCipher integrity,
/// cipher page integrity, schema validity, and optional expected database ID.
pub fn verify_archive_file(
    archive_path: &Path,
    identity: &[u8],
    staging_parent: &Path,
    expected_database_id: Option<&str>,
) -> Result<VerifiedBackupMetadata> {
    let meta = fs::symlink_metadata(archive_path).map_err(|_| Failure::BackupVerificationFailed)?;
    if !meta.is_file() || meta.file_type().is_symlink() {
        return Err(Failure::BackupVerificationFailed);
    }
    if meta.len() == 0 || meta.len() > MAX_ARCHIVE_BYTES {
        return Err(Failure::BackupVerificationFailed);
    }
    let archive = read_bounded(archive_path, MAX_ARCHIVE_BYTES, Failure::BackupTooLarge)?;
    let stage = StagingGuard::create(staging_parent)?;
    let payload = recovery::decrypt(
        identity,
        &archive,
        stage.path(),
        MAX_PAYLOAD_BYTES,
        MAX_ARCHIVE_BYTES,
    )?;
    let header = decode_header(&payload)?;
    if let Some(expected_id) = expected_database_id {
        if header.database_id != expected_id {
            return Err(Failure::BackupVerificationFailed);
        }
    }
    let snapshot_path = stage.path().join("verified-snapshot.db");
    let mut file = open_private_new(&snapshot_path)?;
    let _snapshot_guard = FileGuard::new(snapshot_path.clone());
    file.write_all(&payload[HEADER_SIZE..])
        .and_then(|_| file.sync_all())
        .map_err(|_| Failure::StorageUnavailable)?;
    drop(file);
    verify_file(&snapshot_path)?;
    let db = connect(&snapshot_path, &header.snapshot_key)
        .map_err(|_| Failure::BackupVerificationFailed)?;
    if schema(&db)? != header.schema_version {
        return Err(Failure::BackupVerificationFailed);
    }
    quick_check(&db).map_err(|_| Failure::BackupVerificationFailed)?;
    {
        let mut check = db
            .prepare("PRAGMA cipher_integrity_check")
            .map_err(|_| Failure::BackupVerificationFailed)?;
        if check
            .query([])
            .map_err(|_| Failure::BackupVerificationFailed)?
            .next()
            .map_err(|_| Failure::BackupVerificationFailed)?
            .is_some()
        {
            return Err(Failure::BackupVerificationFailed);
        }
    }
    if header.schema_version == SCHEMA_VERSION {
        validate_schema(&db).map_err(|_| Failure::BackupVerificationFailed)?;
        let stored_id: String = db
            .query_row(
                "SELECT database_id FROM database_metadata WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .map_err(|_| Failure::BackupVerificationFailed)?;
        if stored_id != header.database_id {
            return Err(Failure::BackupVerificationFailed);
        }
    }
    drop(db);
    // Reject wrong-key open of the verified snapshot.
    if connect(&snapshot_path, &*random_key()?).is_ok() {
        return Err(Failure::BackupVerificationFailed);
    }
    Ok(VerifiedBackupMetadata {
        payload_version: header.payload_version,
        schema_version: header.schema_version,
        kind: header.kind,
        database_id: header.database_id,
        created_at: header.created_at,
        snapshot_len: header.snapshot_len,
    })
}

pub(super) fn read_status(
    db: &Connection,
    db_directory: &Path,
    default_target: &Path,
) -> Result<BackupStatus> {
    let default_same_disk = is_same_disk(db_directory, default_target);
    let last_success = db.query_row(
        "SELECT occurred_at, operation FROM audit_events \
         WHERE operation IN ('backup_manual','backup_safety','backup_automatic') AND outcome='success' \
         ORDER BY id DESC LIMIT 1",
        [],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    );
    let (last_success_at, last_success_kind) = match last_success {
        Ok((at, op)) => (Some(at), BackupKind::from_audit_operation(&op)),
        Err(rusqlite::Error::QueryReturnedNoRows) => (None, None),
        Err(_) => return Err(Failure::OperationFailed),
    };
    let last_attempt = db.query_row(
        "SELECT occurred_at, operation, outcome FROM audit_events \
         WHERE operation IN ('backup_manual','backup_safety','backup_automatic') \
         ORDER BY id DESC LIMIT 1",
        [],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        },
    );
    let (last_attempt_at, last_attempt_kind, last_attempt_outcome) = match last_attempt {
        Ok((at, op, outcome)) => (
            Some(at),
            BackupKind::from_audit_operation(&op),
            Some(outcome),
        ),
        Err(rusqlite::Error::QueryReturnedNoRows) => (None, None, None),
        Err(_) => return Err(Failure::OperationFailed),
    };
    Ok(BackupStatus {
        default_target: default_target.to_string_lossy().into_owned(),
        default_same_disk,
        last_success_at,
        last_success_kind,
        last_attempt_at,
        last_attempt_outcome,
        last_attempt_kind,
    })
}

/// Shared Backup creation flow for Manual, Safety, and future Automatic backups.
pub(super) fn create(
    db: &Connection,
    db_directory: &Path,
    target_dir: &Path,
    kind: BackupKind,
    mut on_progress: impl FnMut(BackupStage),
) -> Result<BackupRecord> {
    let result = create_inner(db, db_directory, target_dir, kind, &mut on_progress);
    if result.is_ok() {
        on_progress(BackupStage::Complete);
    } else {
        on_progress(BackupStage::Failed);
    }
    result
}

fn create_inner(
    db: &Connection,
    db_directory: &Path,
    target_dir: &Path,
    kind: BackupKind,
    on_progress: &mut impl FnMut(BackupStage),
) -> Result<BackupRecord> {
    let canonical_target = if !target_dir.is_absolute() {
        return Err(Failure::BackupTargetUnavailable);
    } else {
        let meta = fs::metadata(target_dir).map_err(|error| map_io_error(&error))?;
        if !meta.is_dir() {
            return Err(Failure::BackupTargetUnavailable);
        }
        target_dir
            .canonicalize()
            .map_err(|_| Failure::BackupTargetUnavailable)?
    };
    let same_disk = is_same_disk(db_directory, &canonical_target);

    let (database_id, recovery_recipient, recovery_identity): (String, String, Zeroizing<Vec<u8>>) =
        db.query_row(
            "SELECT database_id, recovery_recipient, recovery_key FROM database_metadata WHERE singleton=1",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    Zeroizing::new(row.get::<_, Vec<u8>>(2)?),
                ))
            },
        )
        .map_err(|_| Failure::DatabaseInvalid)?;
    recovery::verify_binding(&recovery_identity, &recovery_recipient)?;

    let created_at = utc_now(db)?;
    let mut id_bytes = [0u8; 4];
    getrandom::fill(&mut id_bytes).map_err(|_| Failure::OperationFailed)?;
    let file_name = format!(
        "dukkana-backup-{}-{}-{}.age",
        kind.as_str(),
        timestamp_slug(&created_at),
        hex(&id_bytes)
    );
    let final_path = canonical_target.join(&file_name);
    let partial_path = canonical_target.join(format!(".{file_name}.partial"));
    if final_path.exists() {
        return Err(Failure::BackupTargetUnavailable);
    }

    on_progress(BackupStage::Snapshotting);
    let stage = StagingGuard::create(db_directory)?;
    let snapshot_path = stage.path().join("snapshot.db");
    let snapshot_key = random_key()?;
    let schema_version = export_snapshot(db, &snapshot_path, &snapshot_key)?;

    let snapshot_len = fs::metadata(&snapshot_path)
        .map_err(|_| Failure::StorageUnavailable)?
        .len();
    if snapshot_len > MAX_DATABASE_BYTES {
        return Err(Failure::BackupTooLarge);
    }
    let snapshot_bytes = read_bounded(&snapshot_path, MAX_DATABASE_BYTES, Failure::BackupTooLarge)?;
    drop(stage);

    on_progress(BackupStage::Encrypting);
    let payload = encode_payload(
        schema_version,
        kind,
        &snapshot_key,
        &database_id,
        &created_at,
        &snapshot_bytes,
    )?;
    drop(snapshot_bytes);
    let archive = recovery::encrypt(&recovery_recipient, &payload, MAX_ARCHIVE_BYTES)?;
    drop(payload);

    on_progress(BackupStage::Writing);
    let mut partial_file = open_private_new(&partial_path)?;
    let mut partial_guard = FileGuard::new(partial_path.clone());
    partial_file
        .write_all(&archive)
        .and_then(|_| partial_file.sync_all())
        .map_err(|error| map_io_error(&error))?;
    drop(partial_file);
    let size_bytes = archive.len() as u64;
    drop(archive);

    on_progress(BackupStage::Verifying);
    let verified = verify_archive_file(
        &partial_path,
        &recovery_identity,
        db_directory,
        Some(&database_id),
    )?;
    if verified.kind != kind || verified.schema_version != schema_version {
        return Err(Failure::BackupVerificationFailed);
    }

    publish_file(&partial_path, &final_path).map_err(|_| Failure::BackupTargetUnavailable)?;
    partial_guard.disarm();
    sync_directory(&canonical_target).map_err(|_| Failure::BackupTargetUnavailable)?;

    Ok(BackupRecord {
        path: final_path,
        file_name,
        kind,
        schema_version,
        created_at,
        size_bytes,
        same_disk,
        verified: true,
    })
}

/// Ensures the default backup directory exists before inspecting or creating a Backup.
pub fn resolve_target(
    db_directory: &Path,
    default_target: &Path,
    override_target: Option<&Path>,
) -> Result<PathBuf> {
    match override_target {
        Some(path) => {
            let info = inspect_target(db_directory, path)?;
            Ok(PathBuf::from(info.path))
        }
        None => ensure_default_target(default_target),
    }
}

#[cfg(all(test, any(target_os = "macos", windows)))]
mod tests {
    use super::*;
    use crate::database::{keys, Database, Status, DATABASE};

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

    fn setup_ready_db(scratch: &Scratch) -> (Database, Zeroizing<String>, String) {
        let mut db = Database::acquire(&scratch.path()).unwrap();
        db.initialize().unwrap();
        let recovery_key = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let Status::Ready { database_id, .. } = db.status() else {
            panic!("expected ready database");
        };
        (db, recovery_key, database_id)
    }

    fn contains(haystack: &[u8], needle: &[u8]) -> bool {
        !needle.is_empty()
            && haystack
                .windows(needle.len())
                .any(|window| window == needle)
    }

    #[test]
    fn manual_and_safety_backups_are_verified_portable_and_excluded_from_pruning() {
        let scratch = Scratch::new();
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (mut db, recovery_key, database_id) = setup_ready_db(&scratch);

        let mut stages = Vec::new();
        let manual = db
            .create_manual_backup(Some(&target_dir), |stage| stages.push(stage))
            .unwrap();
        assert!(manual.verified);
        assert_eq!(manual.kind, BackupKind::Manual);
        assert_eq!(manual.schema_version, SCHEMA_VERSION);
        assert!(manual.path.exists());
        assert!(!manual.kind.is_prunable());
        assert!(!is_automatic_backup_filename(&manual.file_name));
        assert!(manual.file_name.starts_with("dukkana-backup-manual-"));
        assert!(manual.file_name.ends_with(".age"));
        assert_eq!(
            stages,
            vec![
                BackupStage::Snapshotting,
                BackupStage::Encrypting,
                BackupStage::Writing,
                BackupStage::Verifying,
                BackupStage::Complete,
            ]
        );

        let safety = db.create_safety_backup(&target_dir, |_| {}).unwrap();
        assert!(safety.verified);
        assert_eq!(safety.kind, BackupKind::Safety);
        assert!(!safety.kind.is_prunable());
        assert!(!is_automatic_backup_filename(&safety.file_name));
        assert!(safety.file_name.starts_with("dukkana-backup-safety-"));
        assert!(BackupKind::Automatic.is_prunable());
        assert!(is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T120000Z-deadbeef.age"
        ));

        // Verify both archives independently using recovery identity.
        let manual_meta = verify_archive_file(
            &manual.path,
            recovery_key.as_bytes(),
            &scratch.path(),
            Some(&database_id),
        )
        .unwrap();
        assert_eq!(manual_meta.kind, BackupKind::Manual);
        assert_eq!(manual_meta.database_id, database_id);
        assert_eq!(manual_meta.payload_version, PAYLOAD_VERSION);
        assert_eq!(manual_meta.schema_version, SCHEMA_VERSION);

        let safety_meta = verify_archive_file(
            &safety.path,
            recovery_key.as_bytes(),
            &scratch.path(),
            Some(&database_id),
        )
        .unwrap();
        assert_eq!(safety_meta.kind, BackupKind::Safety);

        // Ensure no plaintext database header or secret bytes leak into backup file or target dir.
        let operating_key = keys::load(&scratch.path()).unwrap();
        for entry in fs::read_dir(&target_dir).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().into_owned();
            assert!(!name.contains(".partial"), "stale partial file: {name}");
            let bytes = fs::read(entry.path()).unwrap();
            assert!(!contains(&bytes, b"SQLite format 3"));
            assert!(!contains(&bytes, recovery_key.as_bytes()));
            assert!(!contains(&bytes, operating_key.as_slice()));
            assert!(!contains(&bytes, database_id.as_bytes()));
        }

        // Ensure no staging directories remain in database directory.
        for entry in fs::read_dir(scratch.path()).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(
                !name.starts_with("backup-stage-"),
                "stale staging directory: {name}"
            );
        }

        // Audit events recorded without secrets.
        let conn = db.connection.as_ref().unwrap();
        let audit_dump: String = conn
            .query_row(
                "SELECT group_concat(operation || ':' || outcome, ',') FROM audit_events",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(audit_dump.contains("backup_manual:success"));
        assert!(audit_dump.contains("backup_safety:success"));
        assert!(!audit_dump.contains(recovery_key.as_str()));
        assert!(!audit_dump.contains(target_dir.to_str().unwrap()));

        let status = db.backup_status(&target_dir).unwrap();
        assert!(status.last_success_at.is_some());
        assert_eq!(status.last_success_kind, Some(BackupKind::Safety));
        assert_eq!(status.last_attempt_outcome.as_deref(), Some("success"));
    }

    #[test]
    fn rejects_tamper_truncation_appended_bytes_wrong_key_and_bad_headers() {
        let scratch = Scratch::new();
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (mut db, recovery_key, database_id) = setup_ready_db(&scratch);
        let record = db.create_manual_backup(Some(&target_dir), |_| {}).unwrap();
        let original = fs::read(&record.path).unwrap();

        let corrupt_dir = tempfile::tempdir().unwrap();

        // Tamper last byte
        let mut tampered = original.clone();
        *tampered.last_mut().unwrap() ^= 0xFF;
        let tampered_path = corrupt_dir.path().join("tampered.age");
        fs::write(&tampered_path, &tampered).unwrap();
        assert_eq!(
            verify_archive_file(
                &tampered_path,
                recovery_key.as_bytes(),
                &scratch.path(),
                Some(&database_id),
            ),
            Err(Failure::BackupVerificationFailed)
        );

        // Truncate
        let truncated_path = corrupt_dir.path().join("truncated.age");
        fs::write(&truncated_path, &original[..original.len() / 2]).unwrap();
        assert_eq!(
            verify_archive_file(
                &truncated_path,
                recovery_key.as_bytes(),
                &scratch.path(),
                Some(&database_id),
            ),
            Err(Failure::BackupVerificationFailed)
        );

        // Append extra byte
        let mut extended = original.clone();
        extended.push(0x42);
        let extended_path = corrupt_dir.path().join("extended.age");
        fs::write(&extended_path, &extended).unwrap();
        assert_eq!(
            verify_archive_file(
                &extended_path,
                recovery_key.as_bytes(),
                &scratch.path(),
                Some(&database_id),
            ),
            Err(Failure::BackupVerificationFailed)
        );

        // Wrong recovery key
        let (other_key, _) = recovery::generate().unwrap();
        assert_eq!(
            verify_archive_file(
                &record.path,
                &other_key,
                &scratch.path(),
                Some(&database_id),
            ),
            Err(Failure::BackupVerificationFailed)
        );

        // Wrong expected database_id
        assert_eq!(
            verify_archive_file(
                &record.path,
                recovery_key.as_bytes(),
                &scratch.path(),
                Some(&"0".repeat(64)),
            ),
            Err(Failure::BackupVerificationFailed)
        );

        // Header checks: bad magic, unsupported version, future schema version
        let valid_snapshot = vec![0u8; MIN_DATABASE_BYTES as usize];
        let mut bad_magic = encode_payload(
            SCHEMA_VERSION,
            BackupKind::Manual,
            &[1u8; 32],
            &database_id,
            "2027-01-01T12:00:00.000Z",
            &valid_snapshot,
        )
        .unwrap();
        bad_magic[0] = b'X';
        assert!(matches!(
            decode_header(&bad_magic),
            Err(Failure::BackupVerificationFailed)
        ));

        let mut bad_version = encode_payload(
            SCHEMA_VERSION,
            BackupKind::Manual,
            &[1u8; 32],
            &database_id,
            "2027-01-01T12:00:00.000Z",
            &valid_snapshot,
        )
        .unwrap();
        bad_version[8..12].copy_from_slice(&99u32.to_le_bytes());
        assert!(matches!(
            decode_header(&bad_version),
            Err(Failure::BackupVerificationFailed)
        ));

        let mut future_schema = encode_payload(
            SCHEMA_VERSION,
            BackupKind::Manual,
            &[1u8; 32],
            &database_id,
            "2027-01-01T12:00:00.000Z",
            &valid_snapshot,
        )
        .unwrap();
        future_schema[12..16].copy_from_slice(&(SCHEMA_VERSION + 1).to_le_bytes());
        assert!(matches!(
            decode_header(&future_schema),
            Err(Failure::SchemaUnsupported)
        ));
    }

    #[test]
    fn target_errors_fail_closed_without_modifying_data_or_previous_backups() {
        let scratch = Scratch::new();
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (mut db, recovery_key, database_id) = setup_ready_db(&scratch);

        // First create a valid backup that must remain intact.
        let good = db.create_manual_backup(Some(&target_dir), |_| {}).unwrap();
        let good_bytes = fs::read(&good.path).unwrap();
        let db_before = fs::read(scratch.path().join(DATABASE)).unwrap();
        assert!(!db_before.is_empty());

        // Absent target
        let absent = target_dir.join("does-not-exist");
        let mut stages = Vec::new();
        assert_eq!(
            db.create_manual_backup(Some(&absent), |stage| stages.push(stage)),
            Err(Failure::BackupTargetUnavailable)
        );
        assert_eq!(stages, vec![BackupStage::Failed]);
        assert!(!absent.exists());

        // Relative target
        assert_eq!(
            db.create_manual_backup(Some(Path::new("relative/backup")), |_| {}),
            Err(Failure::BackupTargetUnavailable)
        );

        // File instead of directory
        let file_target = target_dir.join("not-a-dir.txt");
        fs::write(&file_target, b"synthetic").unwrap();
        assert_eq!(
            db.create_manual_backup(Some(&file_target), |_| {}),
            Err(Failure::BackupTargetUnavailable)
        );

        // Read-only target (non-root Unix)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let ro_dir = target_dir.join("readonly");
            fs::create_dir(&ro_dir).unwrap();
            let mut perms = fs::metadata(&ro_dir).unwrap().permissions();
            perms.set_mode(0o555);
            fs::set_permissions(&ro_dir, perms).unwrap();
            let info = inspect_target(&scratch.path(), &ro_dir).unwrap();
            // Root can write regardless of mode bits; only assert rejection when actually unwritable.
            if !info.writable {
                assert_eq!(
                    db.create_manual_backup(Some(&ro_dir), |_| {}),
                    Err(Failure::BackupTargetUnavailable)
                );
                assert!(fs::read_dir(&ro_dir).unwrap().next().is_none());
            }
            let mut restore_perms = fs::metadata(&ro_dir).unwrap().permissions();
            restore_perms.set_mode(0o755);
            fs::set_permissions(&ro_dir, restore_perms).unwrap();
        }

        // Previous good backup is untouched and still verifies.
        assert_eq!(fs::read(&good.path).unwrap(), good_bytes);
        verify_archive_file(
            &good.path,
            recovery_key.as_bytes(),
            &scratch.path(),
            Some(&database_id),
        )
        .unwrap();

        // Status preserves previous last_success_at while showing latest attempt failed.
        let status = db.backup_status(&target_dir).unwrap();
        assert!(status.last_success_at.is_some());
        assert_eq!(status.last_success_kind, Some(BackupKind::Manual));
        assert_eq!(status.last_attempt_outcome.as_deref(), Some("failure"));
    }

    #[test]
    fn concurrent_wal_writes_produce_consistent_verified_snapshot() {
        let scratch = Scratch::new();
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (mut db, recovery_key, database_id) = setup_ready_db(&scratch);

        // Seed some audit rows before concurrent writing.
        let conn = db.connection.as_ref().unwrap();
        for i in 0..20 {
            crate::database::audit(conn, &format!("seed_{i}"), "success").unwrap();
        }

        let key = keys::load(&scratch.path()).unwrap();
        let db_file = scratch.path().join(DATABASE);
        let writer_conn = connect(&db_file, &key).unwrap();
        let record = std::thread::scope(|scope| {
            let writer = scope.spawn(move || {
                for i in 0..25 {
                    let _ = crate::database::audit(&writer_conn, &format!("conc_{i}"), "success");
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
            });
            let record = db.create_manual_backup(Some(&target_dir), |_| {});
            writer.join().unwrap();
            record
        })
        .unwrap();

        assert!(record.verified);
        let verified = verify_archive_file(
            &record.path,
            recovery_key.as_bytes(),
            &scratch.path(),
            Some(&database_id),
        )
        .unwrap();
        assert_eq!(verified.database_id, database_id);
        assert_eq!(verified.schema_version, SCHEMA_VERSION);
        assert_eq!(verified.kind, BackupKind::Manual);

        // Active database retained all 25 concurrent writes plus seeds.
        let conc_count: u32 = db
            .connection
            .as_ref()
            .unwrap()
            .query_row(
                "SELECT count(*) FROM audit_events WHERE operation LIKE 'conc_%'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(conc_count, 25);

        // Decrypt and inspect the verified snapshot contents directly.
        let archive =
            read_bounded(&record.path, MAX_ARCHIVE_BYTES, Failure::BackupTooLarge).unwrap();
        let verify_stage = StagingGuard::create(&scratch.path()).unwrap();
        let payload = recovery::decrypt(
            recovery_key.as_bytes(),
            &archive,
            verify_stage.path(),
            MAX_PAYLOAD_BYTES,
            MAX_ARCHIVE_BYTES,
        )
        .unwrap();
        let header = decode_header(&payload).unwrap();
        let snap_path = verify_stage.path().join("inspect-snapshot.db");
        let mut snap_file = open_private_new(&snap_path).unwrap();
        snap_file.write_all(&payload[HEADER_SIZE..]).unwrap();
        snap_file.sync_all().unwrap();
        drop(snap_file);
        let snap_db = connect(&snap_path, &header.snapshot_key).unwrap();
        let seed_rows: u32 = snap_db
            .query_row(
                "SELECT count(*) FROM audit_events WHERE operation LIKE 'seed_%'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(seed_rows, 20);
        let mut conc_stmt = snap_db
            .prepare("SELECT operation FROM audit_events WHERE operation LIKE 'conc_%' ORDER BY id")
            .unwrap();
        let conc_ops: Vec<String> = conc_stmt
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let expected_conc: Vec<String> = (0..conc_ops.len()).map(|i| format!("conc_{i}")).collect();
        assert_eq!(conc_ops, expected_conc);
    }

    #[test]
    fn default_target_failure_is_audited_and_status_stays_readable() {
        // Nest the database so the default Backup folder stays inside the scratch directory.
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().canonicalize().unwrap().join("database");
        let mut db = Database::acquire(&directory).unwrap();
        db.initialize().unwrap();
        db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let default_target = db.default_backup_directory();
        fs::write(&default_target, b"synthetic file blocking the folder").unwrap();

        let mut stages = Vec::new();
        let result = db.create_manual_backup(None, |stage| stages.push(stage));
        let status = db.backup_status(&default_target);
        keys::remove(&directory);

        assert_eq!(result, Err(Failure::BackupTargetUnavailable));
        assert_eq!(stages, vec![BackupStage::Failed]);
        assert_eq!(
            status.unwrap().last_attempt_outcome.as_deref(),
            Some("failure")
        );
    }

    #[test]
    fn maps_disk_full_io_errors_to_backup_target_full() {
        assert_eq!(
            map_io_error(&std::io::Error::from(std::io::ErrorKind::StorageFull)),
            Failure::BackupTargetFull
        );
        #[cfg(unix)]
        assert_eq!(
            map_io_error(&std::io::Error::from_raw_os_error(28)),
            Failure::BackupTargetFull
        );
        #[cfg(windows)]
        {
            assert_eq!(
                map_io_error(&std::io::Error::from_raw_os_error(39)),
                Failure::BackupTargetFull
            );
            assert_eq!(
                map_io_error(&std::io::Error::from_raw_os_error(112)),
                Failure::BackupTargetFull
            );
        }
        assert_eq!(
            map_io_error(&std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
            Failure::BackupTargetUnavailable
        );
    }

    #[test]
    fn inspect_target_reports_same_disk_and_cleans_probe_file() {
        let scratch = Scratch::new();
        let local_target = scratch.path().join("local-backups");
        fs::create_dir(&local_target).unwrap();
        let info = inspect_target(&scratch.path(), &local_target).unwrap();
        assert!(info.exists);
        assert!(info.writable);
        assert!(info.same_disk);
        assert!(fs::read_dir(&local_target).unwrap().next().is_none());
    }
}
