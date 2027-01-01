//! Local database ownership and setup lifecycle. Only IPC setup explicitly returns a recovery key.
pub mod backup;
mod keys;
mod recovery;
pub use recovery::set_resource_directory;
use rusqlite::{Connection, OpenFlags};
use rusqlite_migration::{Migrations, M};
use serde::Serialize;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::Duration,
};
use zeroize::Zeroizing;

type Key = [u8; 32];
type Result<T> = std::result::Result<T, Failure>;
const SCHEMA_VERSION: u32 = 1;
const DATABASE: &str = "protected.db";
const STAGING: &str = "initializing.db";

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

const SCHEMA_OBJECTS: [(&str, &str, &str); 4] = [
    ("database_metadata", "table", "CREATE TABLE database_metadata (
        singleton INTEGER PRIMARY KEY CHECK(singleton = 1), database_id TEXT NOT NULL,
        database_key_id TEXT NOT NULL, recovery_key_id TEXT NOT NULL,
        encryption_format TEXT NOT NULL, recovery_format TEXT NOT NULL,
        recovery_key BLOB NOT NULL CHECK(length(recovery_key) = 77), recovery_recipient TEXT NOT NULL CHECK(length(recovery_recipient) = 1959),
        recovery_saved INTEGER NOT NULL CHECK(recovery_saved IN (0,1)))"),
    ("audit_events", "table", "CREATE TABLE audit_events (id INTEGER PRIMARY KEY, occurred_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        operation TEXT NOT NULL, outcome TEXT NOT NULL, actor TEXT)"),
    ("audit_no_update", "trigger", "CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit_events BEGIN SELECT RAISE(ABORT, 'audit append only'); END"),
    ("audit_no_delete", "trigger", "CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit_events BEGIN SELECT RAISE(ABORT, 'audit append only'); END"),
];

fn migrate(db: &mut Connection) -> Result<()> {
    let sql = SCHEMA_OBJECTS.map(|(_, _, sql)| sql).join(";\n");
    Migrations::new(vec![M::up(&sql)])
        .to_latest(db)
        .map_err(|_| Failure::MigrationFailed)
}

fn validate_schema(db: &Connection) -> Result<()> {
    let count: u32 = db
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| Failure::SchemaUnsupported)?;
    if count as usize != SCHEMA_OBJECTS.len() {
        return Err(Failure::SchemaUnsupported);
    }
    for object in SCHEMA_OBJECTS {
        validate_schema_object(db, object)?;
    }
    Ok(())
}

fn validate_schema_object(
    db: &Connection,
    (name, kind, expected): (&str, &str, &str),
) -> Result<()> {
    let sql: String = db
        .query_row(
            "SELECT sql FROM sqlite_schema WHERE name=? AND type=?",
            [name, kind],
            |row| row.get(0),
        )
        .map_err(|_| Failure::SchemaUnsupported)?;
    if sql != expected {
        return Err(Failure::SchemaUnsupported);
    }
    Ok(())
}

fn audit_schema_valid(db: &Connection) -> bool {
    SCHEMA_OBJECTS[1..].iter().all(|&object| validate_schema_object(db, object).is_ok())
        && matches!(db.query_row("SELECT count(*) FROM sqlite_schema WHERE tbl_name='audit_events' AND type='trigger'", [], |row| row.get::<_,u32>(0)), Ok(2))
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
        Ok(Self {
            directory,
            connection: None,
            _owner: owner,
        })
    }

    fn open(&mut self) -> Result<()> {
        self.open_with_key_store(keys::load)
    }

    fn open_with_key_store(
        &mut self,
        load: impl FnOnce(&Path) -> Result<Zeroizing<Key>>,
    ) -> Result<()> {
        let path = self.directory.join(DATABASE);
        verify_file(&path)?;
        let key = load(&self.directory)?;
        let mut db = connect(&path, &key)?;
        if schema(&db)? != SCHEMA_VERSION {
            return Err(Failure::SchemaUnsupported);
        }
        quick_check(&db)?;
        if let Err(reason) = validate_schema(&db) {
            if audit_schema_valid(&db) {
                let _ = audit(&db, "database_open", "failure");
            }
            return Err(reason);
        }
        // Once the current audit schema and integrity are verified, failures can be recorded safely.
        if let Err(reason) =
            Self::connection_status(&db).and_then(|_| Self::verify_recovery_binding(&db))
        {
            let _ = audit(&db, "database_open", "failure");
            return Err(reason);
        }
        if let Err(reason) = configure(&db) {
            let _ = audit(&db, "database_open", "failure");
            return Err(reason);
        }
        let recorded = record_open(&mut db);
        if let Err(reason) = recorded {
            let _ = audit(&db, "database_open", "failure");
            return Err(reason);
        }
        self.connection = Some(db);
        Ok(())
    }

    fn connection_status(db: &Connection) -> Result<Status> {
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
                schema_version: SCHEMA_VERSION,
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
            if exists(&self.directory.join(DATABASE))? {
                self.open()?;
            } else if exists(&self.directory.join(STAGING))? {
                self.initialize()?;
            } else {
                check_orphaned_database(&self.directory)?;
                return match keys::load(&self.directory) {
                    Err(Failure::KeyMissing) => Ok(Status::SetupRequired),
                    Ok(_) => Err(Failure::DatabaseMissing),
                    Err(reason) => Err(reason),
                };
            }
        }
        Self::connection_status(self.connection.as_ref().ok_or(Failure::DatabaseMissing)?)
    }

    pub fn initialize(&mut self) -> Result<()> {
        self.initialize_with_recovery(recovery::generate)
    }

    fn initialize_with_recovery(
        &mut self,
        generate: impl FnOnce() -> Result<(Zeroizing<Vec<u8>>, String)>,
    ) -> Result<()> {
        if self.connection.is_some() {
            return Ok(());
        }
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
                keys::store(&self.directory, &key)?;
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
            0 => migrate(&mut db)?,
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
        publish_file(&stage, &final_path)?;
        sync_directory(&self.directory)?;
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

    pub fn backup_status(&mut self, default_target: &Path) -> Result<backup::BackupStatus> {
        if !matches!(self.status_result()?, Status::Ready { .. }) {
            return Err(Failure::OperationFailed);
        }
        let db = self.connection.as_ref().ok_or(Failure::DatabaseMissing)?;
        backup::read_status(db, &self.directory, default_target)
    }

    /// `None` selects the default local folder. Resolution failures are audited like any other.
    pub fn create_backup(
        &mut self,
        target: Option<&Path>,
        kind: backup::BackupKind,
        mut on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<backup::BackupRecord> {
        if !matches!(self.status_result()?, Status::Ready { .. }) {
            return Err(Failure::OperationFailed);
        }
        let default_target = self.default_backup_directory();
        let db = self.connection.as_ref().ok_or(Failure::DatabaseMissing)?;
        let result = match target {
            Some(path) => Ok(path.to_path_buf()),
            None => backup::resolve_target(&self.directory, &default_target, None)
                .inspect_err(|_| on_progress(backup::BackupStage::Failed)),
        }
        .and_then(|target| backup::create(db, &self.directory, &target, kind, on_progress));
        let outcome = if result.is_ok() { "success" } else { "failure" };
        let _ = audit(db, kind.audit_operation(), outcome);
        result
    }

    pub fn create_manual_backup(
        &mut self,
        target: Option<&Path>,
        on_progress: impl FnMut(backup::BackupStage),
    ) -> Result<backup::BackupRecord> {
        self.create_backup(target, backup::BackupKind::Manual, on_progress)
    }

    // Shared Safety Backup seam for upcoming migration (#35) and Restore (#37) flows.
    #[allow(dead_code)]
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

    #[test]
    fn resumes_after_schema_creation_and_refuses_orphaned_database() {
        let scratch = Scratch::new();
        let path = scratch.path();
        let stage = path.join(STAGING);
        File::create(&stage).unwrap();
        let key = random_key().unwrap();
        keys::store(&path, &key).unwrap();
        let mut conn = connect(&stage, &key).unwrap();
        migrate(&mut conn).unwrap();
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
        let mut db = Database::acquire(&scratch.path()).unwrap();
        db.initialize().unwrap();
        db.connection
            .as_ref()
            .unwrap()
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(db);
        let mut db = Database::acquire(&scratch.path()).unwrap();
        assert!(matches!(
            db.status(),
            Status::RecoveryRequired {
                reason: Failure::SchemaUnsupported
            }
        ));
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
