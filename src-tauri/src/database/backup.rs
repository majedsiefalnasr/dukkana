//! Portable encrypted backup creation and verification.
//!
//! Uses SQLCipher's `sqlcipher_export` for a consistent encrypted snapshot under
//! concurrent WAL writes, then wraps a versioned authenticated header, snapshot
//! key, and encrypted snapshot bytes inside an official Go `age` PQ container.
use super::{
    connect, hex, publish_file, quick_check, random_key, recovery, replace_file, schema,
    sync_directory, valid_identity, validate_schema, verify_file, Failure, Key, Result,
    SCHEMA_VERSION,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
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
pub const AUTOMATIC_RETENTION_COUNT: usize = 7;
pub const AUTOMATIC_SETTINGS_FILE: &str = "backup-settings.json";
const MAX_SETTINGS_BYTES: u64 = 16 * 1024;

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

    #[cfg(test)]
    pub fn is_prunable(self) -> bool {
        matches!(self, Self::Automatic)
    }
}

/// Identifies the owning database in Backup filenames, so several databases can share one
/// folder. A truncated one-way digest keeps the database id itself out of the name.
fn database_tag(database_id: &str) -> String {
    hex(&Sha256::digest(database_id.as_bytes())[..6])
}

/// Returns true only when `file_name` is a prunable automatic Backup of `database_id`:
/// `dukkana-backup-automatic-YYYYMMDDTHHMMSSZ-<8-lowercase-hex>-<database tag>.age`.
/// Manual, Safety, partial, hidden, renamed, untagged files and files of other databases
/// always return false.
pub fn is_automatic_backup_filename(file_name: &str, database_id: &str) -> bool {
    file_name
        .strip_prefix("dukkana-backup-automatic-")
        .and_then(|value| value.strip_suffix(".age"))
        .and_then(|value| value.strip_suffix(&format!("-{}", database_tag(database_id))))
        .is_some_and(is_timestamp_and_suffix)
}

/// Returns true only for the unfinished form of a Backup of `database_id`, of any kind.
fn is_partial_backup_filename(file_name: &str, database_id: &str) -> bool {
    file_name
        .strip_prefix(".dukkana-backup-")
        .and_then(|value| value.strip_suffix(".age.partial"))
        .and_then(|value| value.strip_suffix(&format!("-{}", database_tag(database_id))))
        .and_then(|value| value.split_once('-'))
        .is_some_and(|(kind, rest)| {
            matches!(kind, "manual" | "safety" | "automatic") && is_timestamp_and_suffix(rest)
        })
}

/// Strictly matches `YYYYMMDDTHHMMSSZ-<8-lowercase-hex>` with a real calendar date and time.
fn is_timestamp_and_suffix(value: &str) -> bool {
    let bytes = value.as_bytes();
    // 16 + 1 + 8 = 25 bytes
    if bytes.len() != 25 || bytes[8] != b'T' || bytes[15] != b'Z' || bytes[16] != b'-' {
        return false;
    }
    let hex_ok = bytes[17..25]
        .iter()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b));
    if !hex_ok {
        return false;
    }
    let Some(year) = parse_ascii_u32(&bytes[0..4]) else {
        return false;
    };
    let Some(month) = parse_ascii_u32(&bytes[4..6]) else {
        return false;
    };
    let Some(day) = parse_ascii_u32(&bytes[6..8]) else {
        return false;
    };
    let Some(hour) = parse_ascii_u32(&bytes[9..11]) else {
        return false;
    };
    let Some(minute) = parse_ascii_u32(&bytes[11..13]) else {
        return false;
    };
    let Some(second) = parse_ascii_u32(&bytes[13..15]) else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 59 {
        return false;
    }
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let is_leap =
                (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
            if is_leap {
                29
            } else {
                28
            }
        }
        _ => return false,
    };
    (1..=max_day).contains(&day)
}

fn parse_ascii_u32(bytes: &[u8]) -> Option<u32> {
    let mut value = 0u32;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u32::from(byte - b'0');
    }
    Some(value)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AutomaticScheduleState {
    CompletedToday,
    Due,
}

/// Pure schedule evaluation using local calendar dates (`YYYY-MM-DD`).
/// Prevents duplicate successful automatic backups on the same local day and
/// catches up when the day has rolled over (including after app restart).
pub fn evaluate_automatic_schedule(
    now_local_date: &str,
    last_automatic_success_local_date: Option<&str>,
) -> AutomaticScheduleState {
    match last_automatic_success_local_date {
        Some(last) if last == now_local_date => AutomaticScheduleState::CompletedToday,
        _ => AutomaticScheduleState::Due,
    }
}

/// Non-secret automatic Backup configuration stored alongside the database.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupSettings {
    pub automatic_target: Option<String>,
}

/// Summary of an automatic Backup pruning pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PruneResult {
    pub retained: usize,
    pub pruned: usize,
    pub skipped: usize,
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
    pub automatic_target: Option<String>,
    pub automatic_effective_target: String,
    pub automatic_same_disk: bool,
    pub automatic_target_available: bool,
    pub automatic_schedule: AutomaticScheduleState,
    pub automatic_retention_count: usize,
    pub automatic_retained_copies: usize,
    pub last_automatic_success_at: Option<String>,
    pub last_automatic_attempt_at: Option<String>,
    pub last_automatic_attempt_outcome: Option<String>,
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

pub(super) struct StagingGuard(PathBuf);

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

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for StagingGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Matches `<prefix><16 lowercase hex><suffix>`, the form of this module's temporary names.
fn is_temporary_name(name: &str, prefix: &str, suffix: &str) -> bool {
    name.strip_prefix(prefix)
        .and_then(|value| value.strip_suffix(suffix))
        .is_some_and(|value| {
            value.len() == 16
                && value
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
}

/// Removes staging directories and settings files abandoned by an abrupt exit (story 50). Call
/// only right after taking ownership of `db_directory`, when none can be in use. Best effort:
/// links are never followed and a failure does not block opening the database.
pub(super) fn remove_abandoned_staging(db_directory: &Path) {
    let Ok(entries) = fs::read_dir(db_directory) else {
        return;
    };
    for entry in entries.flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        let (Some(name), Ok(metadata)) = (name.to_str(), fs::symlink_metadata(&path)) else {
            continue;
        };
        if is_link(&metadata) {
            continue;
        }
        if metadata.is_dir() && is_temporary_name(name, "backup-stage-", "") {
            let _ = fs::remove_dir_all(&path);
        } else if metadata.is_file()
            && is_temporary_name(name, &format!(".{AUTOMATIC_SETTINGS_FILE}."), ".tmp")
        {
            let _ = fs::remove_file(&path);
        }
    }
}

/// Removes this database's unfinished archives abandoned by an abrupt exit. The folder may be
/// shared, so every other file is left alone. Best effort, and links are never followed.
fn remove_abandoned_partials(target_dir: &Path, database_id: &str) {
    let Ok(entries) = fs::read_dir(target_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        if name
            .to_str()
            .is_some_and(|name| is_partial_backup_filename(name, database_id))
            && fs::symlink_metadata(&path)
                .is_ok_and(|metadata| metadata.is_file() && !is_link(&metadata))
        {
            let _ = fs::remove_file(&path);
        }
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

pub(super) fn map_io_error(error: &std::io::Error) -> Failure {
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

pub(super) fn open_private_new(path: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).map_err(|error| map_io_error(&error))
}

pub(super) fn is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_type().is_symlink() || metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    metadata.file_type().is_symlink()
}

fn read_bounded(path: &Path, limit: u64, overflow: Failure) -> Result<Zeroizing<Vec<u8>>> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(0x100); // O_NOFOLLOW
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = options
        .open(path)
        .map_err(|_| Failure::BackupVerificationFailed)?;
    let meta = file
        .metadata()
        .map_err(|_| Failure::BackupVerificationFailed)?;
    if !meta.is_file() || is_link(&meta) {
        return Err(Failure::BackupVerificationFailed);
    }
    let mut bytes = Zeroizing::new(Vec::new());
    file.take(limit.saturating_add(1))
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

pub(super) fn utc_now(db: &Connection) -> Result<String> {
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
    if !(MIN_DATABASE_BYTES..=MAX_DATABASE_BYTES).contains(&snapshot_len)
        || snapshot_len % 4096 != 0
    {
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
    let (_stage, _key, metadata) = stage_archive(archive_path, identity, staging_parent)?;
    if expected_database_id.is_some_and(|id| id != metadata.database_id) {
        return Err(Failure::BackupVerificationFailed);
    }
    Ok(metadata)
}

pub(super) fn stage_archive(
    archive_path: &Path,
    identity: &[u8],
    staging_parent: &Path,
) -> Result<(StagingGuard, Zeroizing<Key>, VerifiedBackupMetadata)> {
    let meta = fs::symlink_metadata(archive_path).map_err(|_| Failure::BackupVerificationFailed)?;
    if !meta.is_file() || is_link(&meta) {
        return Err(Failure::BackupVerificationFailed);
    }
    if meta.len() == 0 {
        return Err(Failure::BackupVerificationFailed);
    }
    if meta.len() > MAX_ARCHIVE_BYTES {
        return Err(Failure::BackupTooLarge);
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
    let snapshot_path = stage.path().join("verified-snapshot.db");
    let mut file = open_private_new(&snapshot_path)?;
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
    super::migrations::foreign_key_check(&db).map_err(|_| Failure::BackupVerificationFailed)?;
    drop(db);
    // Reject wrong-key open of the verified snapshot.
    if connect(&snapshot_path, &*random_key()?).is_ok() {
        return Err(Failure::BackupVerificationFailed);
    }
    let metadata = VerifiedBackupMetadata {
        payload_version: header.payload_version,
        schema_version: header.schema_version,
        kind: header.kind,
        database_id: header.database_id,
        created_at: header.created_at,
        snapshot_len: header.snapshot_len,
    };
    Ok((stage, header.snapshot_key, metadata))
}

pub(super) fn stored_database_id(db: &Connection) -> Result<String> {
    db.query_row(
        "SELECT database_id FROM database_metadata WHERE singleton=1",
        [],
        |row| row.get(0),
    )
    .map_err(|_| Failure::DatabaseInvalid)
}

pub(super) fn local_today(db: &Connection) -> Result<String> {
    db.query_row("SELECT date('now','localtime')", [], |row| {
        row.get::<_, String>(0)
    })
    .map_err(|_| Failure::OperationFailed)
}

pub(super) fn last_automatic_success(db: &Connection) -> Result<Option<(String, String)>> {
    match db.query_row(
        "SELECT occurred_at, date(occurred_at,'localtime') FROM audit_events \
         WHERE operation='backup_automatic' AND outcome='success' \
         ORDER BY id DESC LIMIT 1",
        [],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    ) {
        Ok(pair) => Ok(Some(pair)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(_) => Err(Failure::OperationFailed),
    }
}

pub fn load_settings(db_directory: &Path) -> Result<BackupSettings> {
    let path = db_directory.join(AUTOMATIC_SETTINGS_FILE);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BackupSettings::default());
        }
        Err(_) => return Err(Failure::StorageUnavailable),
    };
    if !metadata.file_type().is_file() || metadata.len() > MAX_SETTINGS_BYTES {
        return Err(Failure::OperationFailed);
    }
    let bytes = read_bounded(&path, MAX_SETTINGS_BYTES, Failure::OperationFailed)?;
    let mut settings: BackupSettings =
        serde_json::from_slice(&bytes).map_err(|_| Failure::OperationFailed)?;
    settings.automatic_target = settings
        .automatic_target
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if let Some(target) = settings.automatic_target.as_deref() {
        if target.contains('\0') || !Path::new(target).is_absolute() {
            return Err(Failure::OperationFailed);
        }
    }
    Ok(settings)
}

pub fn save_settings(db_directory: &Path, settings: &BackupSettings) -> Result<()> {
    let normalized = settings
        .automatic_target
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(target) = normalized {
        if target.contains('\0') || !Path::new(target).is_absolute() {
            return Err(Failure::BackupTargetUnavailable);
        }
    }
    let sanitized = BackupSettings {
        automatic_target: normalized.map(str::to_owned),
    };
    let encoded = serde_json::to_vec_pretty(&sanitized).map_err(|_| Failure::OperationFailed)?;
    let mut suffix = [0u8; 8];
    getrandom::fill(&mut suffix).map_err(|_| Failure::OperationFailed)?;
    let temp_path = db_directory.join(format!(".{AUTOMATIC_SETTINGS_FILE}.{}.tmp", hex(&suffix)));
    let final_path = db_directory.join(AUTOMATIC_SETTINGS_FILE);
    let mut file = open_private_new(&temp_path)?;
    let mut guard = FileGuard::new(temp_path.clone());
    file.write_all(&encoded)
        .and_then(|_| file.sync_all())
        .map_err(|error| map_io_error(&error))?;
    drop(file);
    replace_file(&temp_path, &final_path).map_err(|_| Failure::StorageUnavailable)?;
    guard.disarm();
    sync_directory(db_directory).map_err(|_| Failure::StorageUnavailable)?;
    Ok(())
}

/// Counts regular files matching the strict automatic Backup filename pattern of `database_id`.
pub fn count_automatic_backups(target_dir: &Path, database_id: &str) -> usize {
    let Ok(entries) = fs::read_dir(target_dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|entry| {
            let Ok(file_type) = entry.file_type() else {
                return false;
            };
            if !file_type.is_file() {
                return false;
            }
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| is_automatic_backup_filename(name, database_id))
        })
        .count()
}

/// Prunes older automatic Backups of `database_id` after a new one has succeeded and been
/// verified. Never deletes other databases' Backups, manual or Safety Backups, symlinks,
/// non-regular files, dotfiles, `.partial` files, or renamed files. `protected_file_name` is
/// always retained when present.
pub fn prune_automatic_backups(
    target_dir: &Path,
    database_id: &str,
    keep_count: usize,
    protected_file_name: Option<&str>,
) -> Result<PruneResult> {
    if keep_count == 0 {
        return Err(Failure::OperationFailed);
    }
    let entries = fs::read_dir(target_dir).map_err(|error| map_io_error(&error))?;
    let mut candidates = Vec::new();
    let mut protected_found = false;
    let mut skipped = 0usize;

    for entry in entries {
        let entry = entry.map_err(|error| map_io_error(&error))?;
        let Ok(file_type) = entry.file_type() else {
            skipped += 1;
            continue;
        };
        if !file_type.is_file() {
            skipped += 1;
            continue;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            skipped += 1;
            continue;
        };
        if !meta.file_type().is_file() {
            skipped += 1;
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            skipped += 1;
            continue;
        };
        if name.starts_with('.')
            || name.ends_with(".partial")
            || !is_automatic_backup_filename(&name, database_id)
        {
            skipped += 1;
            continue;
        }
        if protected_file_name == Some(name.as_str()) {
            protected_found = true;
            continue;
        }
        candidates.push((name, path));
    }

    // Newest timestamp slug first.
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    let keep_from_candidates = keep_count
        .saturating_sub(usize::from(protected_found))
        .min(candidates.len());
    let to_prune = candidates.split_off(keep_from_candidates);
    let mut pruned = 0usize;
    for (_, path) in to_prune {
        match fs::remove_file(&path) {
            Ok(()) => pruned += 1,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(map_io_error(&error)),
        }
    }
    if pruned > 0 {
        sync_directory(target_dir).map_err(|_| Failure::BackupTargetUnavailable)?;
    }
    Ok(PruneResult {
        retained: candidates.len() + usize::from(protected_found),
        pruned,
        skipped,
    })
}

pub(super) fn read_status(
    db: &Connection,
    db_directory: &Path,
    default_target: &Path,
) -> Result<BackupStatus> {
    let default_same_disk = is_same_disk(db_directory, default_target);
    let settings = load_settings(db_directory)?;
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

    let auto_last_success = last_automatic_success(db)?;
    let last_automatic_success_at = auto_last_success.as_ref().map(|(at, _)| at.clone());
    let last_automatic_success_date = auto_last_success.as_ref().map(|(_, date)| date.as_str());
    let today_local = local_today(db)?;
    let automatic_schedule = evaluate_automatic_schedule(&today_local, last_automatic_success_date);

    let last_auto_attempt = db.query_row(
        "SELECT occurred_at, outcome FROM audit_events \
         WHERE operation='backup_automatic' \
         ORDER BY id DESC LIMIT 1",
        [],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    );
    let (last_automatic_attempt_at, last_automatic_attempt_outcome) = match last_auto_attempt {
        Ok((at, outcome)) => (Some(at), Some(outcome)),
        Err(rusqlite::Error::QueryReturnedNoRows) => (None, None),
        Err(_) => return Err(Failure::OperationFailed),
    };

    let (automatic_effective_target, automatic_same_disk, automatic_target_available) =
        match settings.automatic_target.as_deref() {
            Some(configured) => {
                let configured_path = Path::new(configured);
                match inspect_target(db_directory, configured_path) {
                    Ok(info) => (info.path, info.same_disk, info.writable),
                    Err(_) => (configured.to_owned(), true, false),
                }
            }
            None => {
                let available = if default_target.exists() {
                    inspect_target(db_directory, default_target)
                        .map(|info| info.writable)
                        .unwrap_or(false)
                } else {
                    true
                };
                (
                    default_target.to_string_lossy().into_owned(),
                    default_same_disk,
                    available,
                )
            }
        };
    let automatic_retained_copies = count_automatic_backups(
        Path::new(&automatic_effective_target),
        &stored_database_id(db)?,
    );

    Ok(BackupStatus {
        default_target: default_target.to_string_lossy().into_owned(),
        default_same_disk,
        last_success_at,
        last_success_kind,
        last_attempt_at,
        last_attempt_outcome,
        last_attempt_kind,
        automatic_target: settings.automatic_target,
        automatic_effective_target,
        automatic_same_disk,
        automatic_target_available,
        automatic_schedule,
        automatic_retention_count: AUTOMATIC_RETENTION_COUNT,
        automatic_retained_copies,
        last_automatic_success_at,
        last_automatic_attempt_at,
        last_automatic_attempt_outcome,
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

    // Backups of one `Database` never overlap, so this installation has no partial file in progress.
    // Known limitation: a restored copy on another installation has the same tag, so sharing this
    // folder with it can remove its in-progress partial file (docs/m1-closeout.md).
    remove_abandoned_partials(&canonical_target, &database_id);

    let created_at = utc_now(db)?;
    let mut id_bytes = [0u8; 4];
    getrandom::fill(&mut id_bytes).map_err(|_| Failure::OperationFailed)?;
    let file_name = format!(
        "dukkana-backup-{}-{}-{}-{}.age",
        kind.as_str(),
        timestamp_slug(&created_at),
        hex(&id_bytes),
        database_tag(&database_id)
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

    // Synthetic ids. Tags were computed independently: printf '%s' <id> | shasum -a 256
    const DATABASE_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const TAG_A: &str = "ffe054fe7ae0";
    const DATABASE_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const TAG_B: &str = "a0fab1377f49";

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
    fn restore_replaces_history_and_reprotects_key_on_fresh_and_existing_installations() {
        let source = Scratch::new();
        let fresh = Scratch::new();
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (mut db, identity, database_id) = setup_ready_db(&source);
        let conn = db.connection.as_ref().unwrap();
        super::super::audit(conn, "snapshot_marker", "success").unwrap();
        let archive = db.create_manual_backup(Some(&target_dir), |_| {}).unwrap();
        let conn = db.connection.as_ref().unwrap();
        super::super::audit(conn, "later_marker", "success").unwrap();
        let previous_key = keys::load(&source.path()).unwrap();
        let guard = db.acquire_maintenance_guard().unwrap();
        assert!(matches!(
            db.restore_backup(&archive.path, identity.clone(), true, None),
            Err(Failure::BackupInProgress)
        ));
        drop(guard);
        let mut restored = Database::acquire(&fresh.path()).unwrap();
        let invalid = target_dir.join("invalid.age");
        fs::write(&invalid, b"not an archive").unwrap();
        assert!(restored
            .restore_backup(&invalid, identity.clone(), false, None)
            .is_err());
        assert!(!fresh.path().join(DATABASE).exists());
        assert!(matches!(
            keys::load(&fresh.path()),
            Err(Failure::KeyMissing)
        ));
        assert!(!fresh.path().join("restore.pending").exists());
        assert!(!fresh.path().join("restore.retired").exists());
        for entry in fs::read_dir(fresh.path()).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(
                !name.starts_with("backup-stage-"),
                "stale staging directory after failed first-launch restore: {name}"
            );
        }
        assert!(
            matches!(restored.restore_backup(&archive.path, identity.clone(), false, None).unwrap(), Status::Ready { database_id: id, .. } if id == database_id)
        );
        drop(restored);
        let mut restored = Database::acquire(&fresh.path()).unwrap();
        assert!(
            matches!(restored.status(), Status::Ready { database_id: id, .. } if id == database_id)
        );
        assert!(matches!(
            db.restore_backup(&archive.path, identity.clone(), false, None),
            Err(Failure::RestoreConfirmationRequired)
        ));
        assert!(matches!(
            db.restore_backup(
                &archive.path,
                identity.clone(),
                true,
                Some(&target_dir.join("missing"))
            ),
            Err(Failure::RestoreSafetyBackupUnavailable)
        ));
        assert!(keys::load(&source.path()).unwrap().as_slice() == previous_key.as_slice());
        assert!(
            matches!(db.restore_backup(&archive.path, identity.clone(), true, Some(&target_dir)).unwrap(), Status::Ready { database_id: id, .. } if id == database_id)
        );
        let conn = db.connection.as_ref().unwrap();
        let operations: String = conn
            .query_row(
                "SELECT group_concat(operation || ':' || outcome) FROM audit_events",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(operations.contains("snapshot_marker:success"));
        assert!(operations.contains("restore:success"));
        assert!(!operations.contains("later_marker"));
        let (occurred_at, actor): (String, Option<String>) = conn.query_row("SELECT occurred_at,actor FROM audit_events WHERE operation='restore' AND outcome='success'", [], |row| Ok((row.get(0)?, row.get(1)?))).unwrap();
        assert_eq!(occurred_at.len(), 24);
        assert!(occurred_at.ends_with('Z'));
        assert!(actor.is_none());
        assert!(!operations.contains(identity.as_str()));
        assert!(!operations.contains(target_dir.to_str().unwrap()));
        assert!(keys::load(&source.path()).unwrap().as_slice() != previous_key.as_slice());
        let safety = fs::read_dir(&target_dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .find(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("dukkana-backup-safety-")
            })
            .unwrap();
        let (stage, key, _) =
            stage_archive(&safety.path(), identity.as_bytes(), &source.path()).unwrap();
        let safety_db = connect(&stage.path().join("verified-snapshot.db"), &key).unwrap();
        let later: u32 = safety_db
            .query_row(
                "SELECT count(*) FROM audit_events WHERE operation='later_marker'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(later, 1);
        drop(db);
        let mut reopened = Database::acquire(&source.path()).unwrap();
        assert!(matches!(reopened.status(), Status::Ready { .. }));
    }

    #[test]
    fn restart_resolves_pending_restore_before_or_after_database_swap() {
        let source = Scratch::new();
        let destination = Scratch::new();
        let target = tempfile::tempdir().unwrap();
        let (mut db, identity, source_id) = setup_ready_db(&source);
        let archive = db
            .create_manual_backup(Some(&target.path().canonicalize().unwrap()), |_| {})
            .unwrap();
        let (existing, _, old_id) = setup_ready_db(&destination);
        drop(existing);
        let old_key = keys::load(&destination.path()).unwrap();
        let pending = destination.path().join("restore.pending");
        for swapped in [false, true] {
            let (stage, key, _) =
                stage_archive(&archive.path, identity.as_bytes(), &destination.path()).unwrap();
            publish_file(stage.path(), &pending).unwrap();
            keys::store(&pending, &key).unwrap();
            if swapped {
                replace_file(
                    &pending.join("verified-snapshot.db"),
                    &destination.path().join(DATABASE),
                )
                .unwrap();
            }
            let mut reopened = Database::acquire(&destination.path()).unwrap();
            let Status::Ready { database_id, .. } = reopened.status() else {
                panic!("pending restore did not resolve");
            };
            assert_eq!(
                database_id,
                if swapped { &source_id } else { &old_id }.as_str()
            );
            let operating_key = keys::load(&destination.path()).unwrap();
            assert!(
                operating_key.as_slice()
                    == if swapped {
                        key.as_slice()
                    } else {
                        old_key.as_slice()
                    }
            );
            assert!(!pending.exists());
            assert!(matches!(keys::load(&pending), Err(Failure::KeyMissing)));
        }

        // Cover restore.retired cleanup branch (!exists(&pending) && exists(&retired)).
        let retired = destination.path().join("restore.retired");
        fs::create_dir(&retired).unwrap();
        fs::write(retired.join("stale"), b"leftover").unwrap();
        // On macOS, Keychain entries are external to the directory and can outlive restore.pending.
        #[cfg(target_os = "macos")]
        keys::store(&pending, &old_key).unwrap();
        #[cfg(not(target_os = "macos"))]
        let _ = &old_key;
        let mut reopened = Database::acquire(&destination.path()).unwrap();
        assert!(
            matches!(reopened.status(), Status::Ready { database_id, .. } if database_id == source_id)
        );
        assert!(!pending.exists());
        assert!(!retired.exists());
        assert!(matches!(keys::load(&pending), Err(Failure::KeyMissing)));
    }

    #[test]
    #[ignore = "requires synthetic fixture export or import directory"]
    fn production_restore_fixture() {
        let scratch = Scratch::new();
        if let Some(directory) = std::env::var_os("DUKKANA_RESTORE_EXPORT_DIR") {
            let target = PathBuf::from(directory).canonicalize().unwrap();
            let (mut db, identity, _) = setup_ready_db(&scratch);
            super::super::audit(
                db.connection.as_ref().unwrap(),
                "synthetic_cross_os",
                "success",
            )
            .unwrap();
            let archive = db.create_manual_backup(Some(&target), |_| {}).unwrap();
            fs::rename(archive.path, target.join("synthetic-restore.age")).unwrap();
            let mut file = open_private_new(&target.join("synthetic-restore.identity")).unwrap();
            file.write_all(identity.as_bytes()).unwrap();
            file.sync_all().unwrap();
            println!("Exported production-format synthetic restore fixture");
        } else if let Some(directory) = std::env::var_os("DUKKANA_RESTORE_IMPORT_DIR") {
            let target = PathBuf::from(directory);
            let identity = read_bounded(
                &target.join("synthetic-restore.identity"),
                128,
                Failure::BackupVerificationFailed,
            )
            .unwrap();
            let identity = Zeroizing::new(std::str::from_utf8(&identity).unwrap().to_owned());
            let mut db = Database::acquire(&scratch.path()).unwrap();
            assert!(matches!(db.status(), Status::SetupRequired));
            assert!(matches!(
                db.restore_backup(&target.join("synthetic-restore.age"), identity, false, None)
                    .unwrap(),
                Status::Ready { .. }
            ));
            drop(db);
            let mut db = Database::acquire(&scratch.path()).unwrap();
            assert!(matches!(db.status(), Status::Ready { .. }));
            let count: u32 = db.connection.as_ref().unwrap().query_row("SELECT count(*) FROM audit_events WHERE operation IN ('synthetic_cross_os', 'restore') AND outcome='success'", [], |row| row.get(0)).unwrap();
            assert_eq!(count, 2);
            println!(
                "Imported production-format synthetic restore fixture and reprotected its key"
            );
        } else {
            panic!("synthetic fixture directory is required");
        }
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
        assert!(!is_automatic_backup_filename(
            &manual.file_name,
            &database_id
        ));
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
        assert!(!is_automatic_backup_filename(
            &safety.file_name,
            &database_id
        ));
        assert!(safety.file_name.starts_with("dukkana-backup-safety-"));
        assert!(BackupKind::Automatic.is_prunable());
        assert!(is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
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
        let recipient: String = db
            .connection
            .as_ref()
            .unwrap()
            .query_row(
                "SELECT recovery_recipient FROM database_metadata",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let future_path = corrupt_dir.path().join("future.age");
        fs::write(
            &future_path,
            recovery::encrypt(&recipient, &future_schema, MAX_ARCHIVE_BYTES)
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        let key_before = keys::load(&scratch.path()).unwrap();
        for path in [&tampered_path, &truncated_path, &extended_path] {
            assert!(matches!(
                db.restore_backup(path, recovery_key.clone(), true, Some(&target_dir)),
                Err(Failure::BackupVerificationFailed)
            ));
        }
        assert!(matches!(
            db.restore_backup(
                &record.path,
                Zeroizing::new(std::str::from_utf8(&other_key).unwrap().to_owned()),
                true,
                Some(&target_dir)
            ),
            Err(Failure::BackupVerificationFailed)
        ));
        assert!(matches!(
            db.restore_backup(&future_path, recovery_key.clone(), true, Some(&target_dir)),
            Err(Failure::SchemaUnsupported)
        ));
        assert!(keys::load(&scratch.path()).unwrap().as_slice() == key_before.as_slice());
        assert!(matches!(db.status(), Status::Ready { database_id: id, .. } if id == database_id));
        assert!(!scratch.path().join("restore.pending").exists());
        assert_eq!(fs::read_dir(&target_dir).unwrap().count(), 1);
        let failure_audits: u32 = db
            .connection
            .as_ref()
            .unwrap()
            .query_row(
                "SELECT count(*) FROM audit_events WHERE operation='restore' AND outcome='failure'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(failure_audits, 5);

        // The same newer candidate is refused when the current data is damaged.
        drop(db);
        let database = scratch.path().join(DATABASE);
        fs::write(&database, b"damaged").unwrap();
        let mut db = Database::acquire(&scratch.path()).unwrap();
        assert!(matches!(
            db.restore_backup(&future_path, recovery_key.clone(), true, Some(&target_dir)),
            Err(Failure::SchemaUnsupported)
        ));
        assert_eq!(fs::read(&database).unwrap(), b"damaged");
        assert_eq!(fs::read_dir(&target_dir).unwrap().count(), 1);
    }

    #[test]
    fn rejects_directory_and_symlink_archive_paths() {
        let scratch = Scratch::new();
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (db, recovery_key, database_id) = setup_ready_db(&scratch);

        let dir_archive = target_dir.join("dir.age");
        fs::create_dir(&dir_archive).unwrap();
        assert_eq!(
            verify_archive_file(
                &dir_archive,
                recovery_key.as_bytes(),
                &scratch.path(),
                Some(&database_id),
            ),
            Err(Failure::BackupVerificationFailed)
        );

        #[cfg(unix)]
        {
            let mut db = db;
            let archive = db.create_manual_backup(Some(&target_dir), |_| {}).unwrap();
            let link_archive = target_dir.join("link.age");
            std::os::unix::fs::symlink(&archive.path, &link_archive).unwrap();
            assert_eq!(
                verify_archive_file(
                    &link_archive,
                    recovery_key.as_bytes(),
                    &scratch.path(),
                    Some(&database_id),
                ),
                Err(Failure::BackupVerificationFailed)
            );
        }
        #[cfg(not(unix))]
        let _ = db;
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

    #[test]
    fn automatic_schedule_evaluates_due_catch_up_and_same_day_prevention() {
        assert_eq!(
            evaluate_automatic_schedule("2027-01-01", None),
            AutomaticScheduleState::Due
        );
        assert_eq!(
            evaluate_automatic_schedule("2027-01-01", Some("2026-12-31")),
            AutomaticScheduleState::Due
        );
        assert_eq!(
            evaluate_automatic_schedule("2027-01-01", Some("2027-01-01")),
            AutomaticScheduleState::CompletedToday
        );
        // Catch up on launch after multiple days closed.
        assert_eq!(
            evaluate_automatic_schedule("2027-01-10", Some("2027-01-01")),
            AutomaticScheduleState::Due
        );
    }

    #[test]
    fn automatic_filename_matching_rejects_manual_safety_partial_dot_and_renamed_files() {
        assert!(is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-manual-20270101T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-safety-20270101T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            ".dukkana-backup-automatic-20270101T120000Z-deadbeef-ffe054fe7ae0.age.partial",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T120000Z-deadbeef-ffe054fe7ae0.age.partial",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T120000Z-DEADBEEF-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "renamed-automatic-20270101T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T120000Z-short-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "../dukkana-backup-automatic-20270101T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        // Invalid calendar dates and clock times.
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-99999999T999999Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20270229T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(is_automatic_backup_filename(
            "dukkana-backup-automatic-20240229T235959Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20271301T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20270431T120000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T240000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T126000Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
        assert!(!is_automatic_backup_filename(
            "dukkana-backup-automatic-20270101T120060Z-deadbeef-ffe054fe7ae0.age",
            DATABASE_A
        ));
    }

    #[test]
    fn automatic_filename_matching_requires_the_exact_tag_of_the_same_database() {
        assert_eq!(database_tag(DATABASE_A), TAG_A);
        assert_eq!(database_tag(DATABASE_B), TAG_B);
        let stem = "dukkana-backup-automatic-20270101T120000Z-deadbeef";
        assert!(is_automatic_backup_filename(
            &format!("{stem}-{TAG_B}.age"),
            DATABASE_B
        ));
        for name in [
            format!("{stem}-{TAG_B}.age"),
            format!("{stem}.age"),
            format!("{stem}-.age"),
            format!("{stem}-{}.age", TAG_A.to_uppercase()),
            format!("{stem}-{}.age", &TAG_A[..11]),
            format!("{stem}-{TAG_A}0.age"),
            format!("{stem}-{TAG_A}-{TAG_A}.age"),
            format!("{stem}-{TAG_A}-{TAG_B}.age"),
            format!("{stem}{TAG_A}.age"),
        ] {
            assert!(!is_automatic_backup_filename(&name, DATABASE_A), "{name}");
        }
    }

    #[test]
    fn prune_keeps_seven_newest_automatic_and_protects_manual_safety_partial_renamed_and_non_regular(
    ) {
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();

        let mut auto_names = Vec::new();
        for day in 1..=9u8 {
            let name =
                format!("dukkana-backup-automatic-202701{day:02}T090000Z-0000000{day}-{TAG_A}.age");
            fs::write(target_dir.join(&name), format!("auto-{day}")).unwrap();
            auto_names.push(name);
        }

        let manual = "dukkana-backup-manual-20260101T090000Z-aaaaaaaa-ffe054fe7ae0.age";
        let safety = "dukkana-backup-safety-20260101T090000Z-bbbbbbbb-ffe054fe7ae0.age";
        let partial =
            ".dukkana-backup-automatic-20260101T090000Z-cccccccc-ffe054fe7ae0.age.partial";
        let renamed = "keep-me-backup-20260101T090000Z-dddddddd-ffe054fe7ae0.age";
        let subdir = "dukkana-backup-automatic-20260101T090000Z-eeeeeeee-ffe054fe7ae0.age";
        fs::write(target_dir.join(manual), b"manual").unwrap();
        fs::write(target_dir.join(safety), b"safety").unwrap();
        fs::write(target_dir.join(partial), b"partial").unwrap();
        fs::write(target_dir.join(renamed), b"renamed").unwrap();
        fs::create_dir(target_dir.join(subdir)).unwrap();

        #[cfg(unix)]
        {
            let link_target = target_dir.join("external-target.bin");
            fs::write(&link_target, b"outside").unwrap();
            let symlink_name =
                "dukkana-backup-automatic-20250101T090000Z-ffffffff-ffe054fe7ae0.age";
            std::os::unix::fs::symlink(&link_target, target_dir.join(symlink_name)).unwrap();
        }

        // Explicitly protect the oldest automatic file as if it were the just-verified copy.
        let result = prune_automatic_backups(
            &target_dir,
            DATABASE_A,
            AUTOMATIC_RETENTION_COUNT,
            Some(&auto_names[0]),
        )
        .unwrap();
        assert_eq!(result.retained, AUTOMATIC_RETENTION_COUNT);
        assert_eq!(result.pruned, 2);
        assert!(result.skipped >= 5);

        // Protected file and 6 newest (days 4..=9) remain; days 2 and 3 pruned.
        assert!(target_dir.join(&auto_names[0]).exists());
        assert!(!target_dir.join(&auto_names[1]).exists());
        assert!(!target_dir.join(&auto_names[2]).exists());
        for name in &auto_names[3..9] {
            assert!(target_dir.join(name).exists());
        }

        // Manual, safety, partial, renamed, directory, and symlink are never deleted.
        assert!(target_dir.join(manual).exists());
        assert!(target_dir.join(safety).exists());
        assert!(target_dir.join(partial).exists());
        assert!(target_dir.join(renamed).exists());
        assert!(target_dir.join(subdir).is_dir());
        #[cfg(unix)]
        assert!(target_dir
            .join("dukkana-backup-automatic-20250101T090000Z-ffffffff-ffe054fe7ae0.age")
            .symlink_metadata()
            .unwrap()
            .file_type()
            .is_symlink());

        // Reject keep_count == 0.
        assert_eq!(
            prune_automatic_backups(&target_dir, DATABASE_A, 0, None),
            Err(Failure::OperationFailed)
        );
    }

    fn seed_automatic(target_dir: &Path, tag: &str, count: u8) -> Vec<PathBuf> {
        (1..=count)
            .map(|day| {
                let path = target_dir.join(format!(
                    "dukkana-backup-automatic-202612{day:02}T080000Z-0000000{day}-{tag}.age"
                ));
                fs::write(&path, b"synthetic older copy").unwrap();
                path
            })
            .collect()
    }

    #[test]
    fn databases_sharing_a_folder_never_prune_or_count_each_other() {
        let (first_scratch, second_scratch) = (Scratch::new(), Scratch::new());
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (mut first, _, first_id) = setup_ready_db(&first_scratch);
        let (mut second, _, second_id) = setup_ready_db(&second_scratch);
        assert_ne!(database_tag(&first_id), database_tag(&second_id));

        let first_old = seed_automatic(&target_dir, &database_tag(&first_id), 7);
        let second_old = seed_automatic(&target_dir, &database_tag(&second_id), 9);
        // Names written before the tag existed have no known owner.
        let untagged = target_dir.join("dukkana-backup-automatic-20261101T080000Z-00000001.age");
        fs::write(&untagged, b"synthetic untagged copy").unwrap();

        let created = first
            .run_automatic_backup_at(Some(&target_dir), "2099-01-01", |_| {})
            .unwrap()
            .unwrap();
        assert!(created
            .file_name
            .ends_with(&format!("-{}.age", database_tag(&first_id))));
        assert!(!created.file_name.contains(&first_id));
        assert!(!first_old[0].exists());
        assert!(first_old[1..].iter().all(|path| path.exists()));
        assert!(second_old.iter().all(|path| path.exists()));
        assert!(untagged.exists());
        assert_eq!(count_automatic_backups(&target_dir, &first_id), 7);
        assert_eq!(count_automatic_backups(&target_dir, &second_id), 9);
        let retained = |db: &mut Database| {
            db.backup_status(&target_dir)
                .unwrap()
                .automatic_retained_copies
        };
        assert_eq!(retained(&mut first), 7);
        assert_eq!(retained(&mut second), 9);

        second
            .run_automatic_backup_at(Some(&target_dir), "2099-01-01", |_| {})
            .unwrap()
            .unwrap();
        assert!(second_old[..3].iter().all(|path| !path.exists()));
        assert!(second_old[3..].iter().all(|path| path.exists()));
        assert!(created.path.exists());
        assert!(untagged.exists());
        assert_eq!(count_automatic_backups(&target_dir, &first_id), 7);
        assert_eq!(count_automatic_backups(&target_dir, &second_id), 7);
    }

    #[test]
    fn taking_ownership_removes_only_abandoned_staging() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let outside = tempfile::tempdir().unwrap();
        let outside_file = outside.path().join("synthetic-outside");
        fs::write(&outside_file, b"untouched").unwrap();

        let stage = path.join("backup-stage-0123456789abcdef");
        fs::create_dir(&stage).unwrap();
        fs::write(stage.join("verify-in-0123456789abcdef.age"), b"synthetic").unwrap();
        let settings_temp = path.join(".backup-settings.json.0123456789abcdef.tmp");
        fs::write(&settings_temp, b"synthetic").unwrap();

        let kept_files = [
            "backup-stage-fedcba9876543210",
            "backup-settings.json",
            ".backup-settings.json.tmp",
            ".backup-settings.json.ABCDEF0123456789.tmp",
            ".other.json.0123456789abcdef.tmp",
        ];
        for name in kept_files {
            fs::write(path.join(name), b"synthetic").unwrap();
        }
        let kept_directories = [
            "backup-stage-notes",
            "backup-stage-0123456789abcdef0",
            ".backup-settings.json.fedcba9876543210.tmp",
            "restore.pending",
        ];
        for name in kept_directories {
            fs::create_dir(path.join(name)).unwrap();
            fs::write(path.join(name).join("inner"), b"synthetic").unwrap();
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(outside.path(), stage.join("link")).unwrap();
            symlink(outside.path(), path.join("backup-stage-aaaaaaaaaaaaaaaa")).unwrap();
            symlink(
                &outside_file,
                path.join(".backup-settings.json.aaaaaaaaaaaaaaaa.tmp"),
            )
            .unwrap();
        }

        let owner = Database::acquire(&path).unwrap();
        assert!(!stage.exists());
        assert!(!settings_temp.exists());
        for name in kept_files {
            assert!(path.join(name).is_file(), "{name}");
        }
        for name in kept_directories {
            assert!(path.join(name).join("inner").is_file(), "{name}");
        }
        assert_eq!(fs::read(&outside_file).unwrap(), b"untouched");
        #[cfg(unix)]
        for name in [
            "backup-stage-aaaaaaaaaaaaaaaa",
            ".backup-settings.json.aaaaaaaaaaaaaaaa.tmp",
        ] {
            assert!(path.join(name).is_symlink(), "{name}");
        }

        // Staging of a running owner is never touched by a second instance.
        let in_use = StagingGuard::create(&path).unwrap();
        assert!(matches!(
            Database::acquire(&path),
            Err(Failure::AlreadyOwned)
        ));
        assert!(in_use.path().is_dir());
        drop(owner);
    }

    #[test]
    fn new_backup_removes_only_its_own_abandoned_partial_files() {
        let scratch = Scratch::new();
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (mut db, _, database_id) = setup_ready_db(&scratch);
        let tag = database_tag(&database_id);
        let abandoned = ["manual", "safety", "automatic"].map(|kind| {
            target_dir.join(format!(
                ".dukkana-backup-{kind}-20270101T120000Z-deadbeef-{tag}.age.partial"
            ))
        });
        let finished = target_dir.join(format!(
            "dukkana-backup-manual-20270101T120000Z-deadbeef-{tag}.age"
        ));
        let mut kept = vec![finished];
        kept.extend(
            [
                format!(".dukkana-backup-manual-20270101T120000Z-deadbeef-{TAG_A}.age.partial"),
                ".dukkana-backup-manual-20270101T120000Z-deadbeef.age.partial".to_owned(),
                format!(".dukkana-backup-other-20270101T120000Z-deadbeef-{tag}.age.partial"),
                format!(".dukkana-backup-manual-20270229T120000Z-deadbeef-{tag}.age.partial"),
                format!("dukkana-backup-manual-20270101T120000Z-deadbeef-{tag}.age.partial"),
                format!(".dukkana-backup-manual-20270101T120000Z-deadbeef-{tag}.age.partial.txt"),
            ]
            .map(|name| target_dir.join(name)),
        );
        for path in abandoned.iter().chain(&kept) {
            fs::write(path, b"synthetic").unwrap();
        }
        let directory = target_dir.join(format!(
            ".dukkana-backup-manual-20270101T120000Z-aaaaaaaa-{tag}.age.partial"
        ));
        fs::create_dir(&directory).unwrap();
        #[cfg(unix)]
        let link = {
            let link = target_dir.join(format!(
                ".dukkana-backup-manual-20270101T120000Z-bbbbbbbb-{tag}.age.partial"
            ));
            std::os::unix::fs::symlink(&kept[0], &link).unwrap();
            link
        };

        // Looking at the folder is not enough; only a new Backup there cleans it.
        db.backup_status(&target_dir).unwrap();
        assert!(abandoned.iter().all(|path| path.exists()));
        let record = db.create_manual_backup(Some(&target_dir), |_| {}).unwrap();
        assert!(record.path.exists());
        assert!(abandoned.iter().all(|path| !path.exists()));
        for path in &kept {
            assert_eq!(fs::read(path).unwrap(), b"synthetic", "{path:?}");
        }
        assert!(directory.is_dir());
        #[cfg(unix)]
        assert!(link.is_symlink());
    }

    #[test]
    fn restored_database_keeps_pruning_its_own_automatic_backups() {
        let (source, replacement) = (Scratch::new(), Scratch::new());
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let (mut db, identity, database_id) = setup_ready_db(&source);
        let old = seed_automatic(&target_dir, &database_tag(&database_id), 6);
        let before = db
            .run_automatic_backup_at(Some(&target_dir), "2099-01-01", |_| {})
            .unwrap()
            .unwrap();
        drop(db);
        assert_eq!(count_automatic_backups(&target_dir, &database_id), 7);

        let mut restored = Database::acquire(&replacement.path()).unwrap();
        assert!(matches!(
            restored.restore_backup(&before.path, identity, false, None),
            Ok(Status::Ready { .. })
        ));
        let after = restored
            .run_automatic_backup_at(Some(&target_dir), "2099-01-02", |_| {})
            .unwrap()
            .unwrap();
        assert!(!old[0].exists());
        assert!(old[1..].iter().all(|path| path.exists()));
        assert!(before.path.exists());
        assert!(after.path.exists());
        assert_eq!(count_automatic_backups(&target_dir, &database_id), 7);
    }

    #[test]
    fn settings_round_trip_and_reject_relative_paths() {
        let scratch = Scratch::new();
        let dir = scratch.path();
        assert_eq!(load_settings(&dir).unwrap(), BackupSettings::default());

        let relative = BackupSettings {
            automatic_target: Some("relative/backups".to_owned()),
        };
        assert_eq!(
            save_settings(&dir, &relative),
            Err(Failure::BackupTargetUnavailable)
        );

        let target = tempfile::tempdir().unwrap();
        let canonical = target.path().canonicalize().unwrap();
        let saved = BackupSettings {
            automatic_target: Some(canonical.to_string_lossy().into_owned()),
        };
        save_settings(&dir, &saved).unwrap();
        assert_eq!(load_settings(&dir).unwrap(), saved);

        save_settings(&dir, &BackupSettings::default()).unwrap();
        assert_eq!(load_settings(&dir).unwrap(), BackupSettings::default());

        // Malformed JSON rejected.
        let settings_path = dir.join(AUTOMATIC_SETTINGS_FILE);
        fs::write(&settings_path, b"{not json").unwrap();
        assert_eq!(load_settings(&dir), Err(Failure::OperationFailed));

        // Relative target in persisted JSON rejected.
        fs::write(&settings_path, br#"{"automatic_target":"relative/path"}"#).unwrap();
        assert_eq!(load_settings(&dir), Err(Failure::OperationFailed));

        // Oversized (>16 KiB) settings file rejected.
        let oversized = vec![b' '; (MAX_SETTINGS_BYTES + 1) as usize];
        fs::write(&settings_path, oversized).unwrap();
        assert_eq!(load_settings(&dir), Err(Failure::OperationFailed));

        // Directory in place of settings file rejected.
        fs::remove_file(&settings_path).unwrap();
        fs::create_dir(&settings_path).unwrap();
        assert_eq!(load_settings(&dir), Err(Failure::OperationFailed));
        fs::remove_dir(&settings_path).unwrap();

        // Symlink in place of settings file rejected.
        #[cfg(unix)]
        {
            let real_file = dir.join("real-settings.json");
            fs::write(&real_file, b"{}").unwrap();
            std::os::unix::fs::symlink(&real_file, &settings_path).unwrap();
            assert_eq!(load_settings(&dir), Err(Failure::OperationFailed));
            fs::remove_file(&settings_path).unwrap();
        }
    }

    #[test]
    fn set_automatic_backup_target_rejects_invalid_and_resets_to_default() {
        struct DbKeyGuard(PathBuf);
        impl Drop for DbKeyGuard {
            fn drop(&mut self) {
                keys::remove(&self.0);
            }
        }
        let scratch = Scratch::new();
        let db_dir = scratch.path().join("database");
        let _key_guard = DbKeyGuard(db_dir.clone());
        let mut db = Database::acquire(&db_dir).unwrap();
        db.initialize().unwrap();
        db.recovery_key().unwrap();
        db.confirm(true).unwrap();

        assert_eq!(
            db.set_automatic_backup_target(Some(Path::new("relative/dir"))),
            Err(Failure::BackupTargetUnavailable)
        );
        assert_eq!(
            db.set_automatic_backup_target(Some(&scratch.path().join("does-not-exist"))),
            Err(Failure::BackupTargetUnavailable)
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let readonly = tempfile::tempdir().unwrap();
            let readonly_path = readonly.path().canonicalize().unwrap();
            let original = fs::metadata(&readonly_path).unwrap().permissions();
            let mut restricted = original.clone();
            restricted.set_mode(0o555);
            fs::set_permissions(&readonly_path, restricted).unwrap();
            let result = db.set_automatic_backup_target(Some(&readonly_path));
            fs::set_permissions(&readonly_path, original).unwrap();
            assert_eq!(result, Err(Failure::BackupTargetUnavailable));
        }

        let target = tempfile::tempdir().unwrap();
        let canonical = target.path().canonicalize().unwrap();
        let configured = db.set_automatic_backup_target(Some(&canonical)).unwrap();
        assert_eq!(configured.path, canonical.to_string_lossy());

        let reset = db.set_automatic_backup_target(None).unwrap();
        assert_eq!(
            reset.path,
            db.default_backup_directory()
                .canonicalize()
                .unwrap()
                .to_string_lossy()
        );
        assert_eq!(
            load_settings(db.directory()).unwrap(),
            BackupSettings::default()
        );
    }

    #[test]
    fn automatic_backup_integration_prevents_duplicates_conflicts_and_prunes_only_after_success() {
        struct DbKeyGuard(PathBuf);
        impl Drop for DbKeyGuard {
            fn drop(&mut self) {
                keys::remove(&self.0);
            }
        }
        let scratch = Scratch::new();
        let db_dir = scratch.path().join("database");
        let _key_guard = DbKeyGuard(db_dir.clone());
        let target = tempfile::tempdir().unwrap();
        let target_dir = target.path().canonicalize().unwrap();
        let mut db = Database::acquire(&db_dir).unwrap();
        db.initialize().unwrap();
        let recovery_key = db.recovery_key().unwrap();
        db.confirm(true).unwrap();
        let Status::Ready { database_id, .. } = db.status() else {
            panic!("expected ready database");
        };

        // Configure automatic target.
        let info = db.set_automatic_backup_target(Some(&target_dir)).unwrap();
        assert_eq!(info.path, target_dir.to_string_lossy());
        assert!(info.writable);

        // Seed 7 existing automatic copies plus a manual and safety copy.
        let tag = database_tag(&database_id);
        for day in 1..=7u8 {
            let name =
                format!("dukkana-backup-automatic-202612{day:02}T080000Z-0000000{day}-{tag}.age");
            fs::write(target_dir.join(&name), format!("old-auto-{day}")).unwrap();
        }
        let manual = db.create_manual_backup(Some(&target_dir), |_| {}).unwrap();
        let safety = db.create_safety_backup(&target_dir, |_| {}).unwrap();

        // Maintenance guard blocks concurrent automatic/manual backups.
        {
            let _guard = db.acquire_maintenance_guard().unwrap();
            assert_eq!(
                db.create_manual_backup(Some(&target_dir), |_| {}),
                Err(Failure::BackupInProgress)
            );
            assert_eq!(
                db.run_automatic_backup_if_due(|_| {}),
                Err(Failure::BackupInProgress)
            );
        }

        // First automatic run succeeds, verifies container, logs audit, and prunes only oldest.
        let today = {
            let conn = db.connection.as_ref().unwrap();
            local_today(conn).unwrap()
        };
        let mut stages = Vec::new();
        let first = db
            .run_automatic_backup_at(None, &today, |stage| stages.push(stage))
            .unwrap()
            .expect("expected automatic backup to run when due");
        assert!(first.verified);
        assert_eq!(first.kind, BackupKind::Automatic);
        assert!(is_automatic_backup_filename(&first.file_name, &database_id));
        assert_eq!(stages.last(), Some(&BackupStage::Complete));

        let meta = verify_archive_file(
            &first.path,
            recovery_key.as_bytes(),
            &scratch.path(),
            Some(&database_id),
        )
        .unwrap();
        assert_eq!(meta.kind, BackupKind::Automatic);
        assert_eq!(meta.database_id, database_id);

        // Exactly 7 automatic copies retained; oldest (day 1) pruned; manual and safety kept.
        assert_eq!(
            count_automatic_backups(&target_dir, &database_id),
            AUTOMATIC_RETENTION_COUNT
        );
        assert!(!target_dir
            .join(format!(
                "dukkana-backup-automatic-20261201T080000Z-00000001-{tag}.age"
            ))
            .exists());
        assert!(first.path.exists());
        assert!(manual.path.exists());
        assert!(safety.path.exists());

        // Same local day does not create a duplicate automatic backup.
        let duplicate = db.run_automatic_backup_at(None, &today, |_| {}).unwrap();
        assert!(duplicate.is_none());

        // Status reflects completed_today, retention count, and last automatic success.
        let default_target = db.default_backup_directory();
        let status = db.backup_status(&default_target).unwrap();
        assert_eq!(
            status.automatic_schedule,
            AutomaticScheduleState::CompletedToday
        );
        assert_eq!(status.automatic_retention_count, AUTOMATIC_RETENTION_COUNT);
        assert_eq!(status.automatic_retained_copies, AUTOMATIC_RETENTION_COUNT);
        assert!(status.last_automatic_success_at.is_some());
        assert_eq!(
            status.last_automatic_attempt_outcome.as_deref(),
            Some("success")
        );

        // Audit log records backup_automatic without secrets.
        let conn = db.connection.as_ref().unwrap();
        let audit_dump: String = conn
            .query_row(
                "SELECT group_concat(operation || ':' || outcome, ',') FROM audit_events",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(audit_dump.contains("backup_automatic:success"));
        assert!(!audit_dump.contains(recovery_key.as_str()));

        // Missing configured destination on a later day fails visibly without fallback or pruning.
        let missing_dir = target_dir.join("unplugged-drive");
        let mut fail_stages = Vec::new();
        let fail_result = db.run_automatic_backup_at(Some(&missing_dir), "2099-01-01", |stage| {
            fail_stages.push(stage)
        });
        assert_eq!(fail_result, Err(Failure::BackupTargetUnavailable));
        assert_eq!(fail_stages, vec![BackupStage::Failed]);
        assert!(!default_target.exists());
        assert_eq!(
            count_automatic_backups(&target_dir, &database_id),
            AUTOMATIC_RETENTION_COUNT
        );
        assert!(manual.path.exists());
        assert!(safety.path.exists());
        let after_fail = db.backup_status(&default_target).unwrap();
        assert_eq!(
            after_fail.last_automatic_attempt_outcome.as_deref(),
            Some("failure")
        );
    }
}
