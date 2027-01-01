//! Local database ownership and setup lifecycle. Only IPC setup explicitly returns a recovery key.
mod keys;
use rusqlite::{Connection, OpenFlags};
use rusqlite_migration::{Migrations, M};
use serde::Serialize;
use std::{
    fs::{self, File, OpenOptions},
    io::Read,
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

fn verify_file(path: &Path) -> Result<()> {
    let mut file = File::open(path).map_err(|_| Failure::DatabaseInvalid)?;
    let length = file.metadata().map_err(|_| Failure::DatabaseInvalid)?.len();
    let mut header = [0; 16];
    file.read_exact(&mut header)
        .map_err(|_| Failure::DatabaseInvalid)?;
    if length < 4096 || &header == b"SQLite format 3\0" {
        return Err(Failure::DatabaseInvalid);
    }
    Ok(())
}

fn schema(db: &Connection) -> Result<u32> {
    db.pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| Failure::SchemaUnsupported)
}

fn migrate(db: &mut Connection) -> Result<()> {
    Migrations::new(vec![M::up("CREATE TABLE database_metadata (
        singleton INTEGER PRIMARY KEY CHECK(singleton = 1), database_id TEXT NOT NULL,
        database_key_id TEXT NOT NULL, recovery_key_id TEXT NOT NULL,
        encryption_format TEXT NOT NULL, recovery_format TEXT NOT NULL,
        recovery_key BLOB NOT NULL CHECK(length(recovery_key) = 32),
        recovery_saved INTEGER NOT NULL CHECK(recovery_saved IN (0,1)));
        CREATE TABLE audit_events (id INTEGER PRIMARY KEY, occurred_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        operation TEXT NOT NULL, outcome TEXT NOT NULL, actor TEXT);
        CREATE TRIGGER audit_no_update BEFORE UPDATE ON audit_events BEGIN SELECT RAISE(ABORT, 'audit append only'); END;
        CREATE TRIGGER audit_no_delete BEFORE DELETE ON audit_events BEGIN SELECT RAISE(ABORT, 'audit append only'); END;")]).to_latest(db).map_err(|_| Failure::MigrationFailed)
}

fn audit(db: &Connection, operation: &str, outcome: &str) -> Result<()> {
    db.execute(
        "INSERT INTO audit_events(operation,outcome) VALUES (?,?)",
        [operation, outcome],
    )
    .map_err(|_| Failure::OperationFailed)?;
    Ok(())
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
        let db = connect(&path, &key)?;
        if schema(&db)? != SCHEMA_VERSION {
            return Err(Failure::SchemaUnsupported);
        }
        let check: String = db
            .pragma_query_value(None, "quick_check", |row| row.get(0))
            .map_err(|_| Failure::DatabaseInvalid)?;
        if check != "ok" {
            return Err(Failure::DatabaseInvalid);
        }
        // Validate metadata before admitting normal operations.
        Self::connection_status(&db)?;
        if let Err(reason) = configure(&db) {
            let _ = audit(&db, "database_open", "failure");
            return Err(reason);
        }
        audit(&db, "key_access", "success")?;
        audit(&db, "database_open", "success")?;
        self.connection = Some(db);
        Ok(())
    }

    fn connection_status(db: &Connection) -> Result<Status> {
        let (id, saved, format, recovery_format): (String, bool, String, String) = db.query_row("SELECT database_id,recovery_saved,encryption_format,recovery_format FROM database_metadata WHERE singleton=1", [], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?))).map_err(|_| Failure::DatabaseInvalid)?;
        if id.len() != 64 || format != "sqlcipher-4" || recovery_format != "random-hex-v1" {
            return Err(Failure::DatabaseInvalid);
        }
        Ok(if saved {
            Status::Ready {
                database_id: id,
                schema_version: SCHEMA_VERSION,
            }
        } else {
            Status::ConfirmationRequired
        })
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
        if self.connection.is_some() {
            return Ok(());
        }
        let final_path = self.directory.join(DATABASE);
        if exists(&final_path)? {
            return self.open();
        }
        check_orphaned_database(&self.directory)?;
        let stage = self.directory.join(STAGING);
        let key = match keys::load(&self.directory) {
            Ok(key) if exists(&stage)? => key,
            Ok(_) => return Err(Failure::DatabaseMissing),
            Err(Failure::KeyMissing) => {
                if exists(&stage)? {
                    if fs::metadata(&stage)
                        .map_err(|_| Failure::StorageUnavailable)?
                        .len()
                        != 0
                    {
                        return Err(Failure::KeyMissing);
                    }
                } else {
                    OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&stage)
                        .map_err(|_| Failure::StorageUnavailable)?
                        .sync_all()
                        .map_err(|_| Failure::StorageUnavailable)?;
                }
                let key = random_key()?;
                keys::store(&self.directory, &key)?;
                key
            }
            Err(reason) => return Err(reason),
        };
        let length = fs::metadata(&stage)
            .map_err(|_| Failure::StorageUnavailable)?
            .len();
        if length != 0 {
            verify_file(&stage)?;
        }
        let mut db = connect(&stage, &key)?;
        match schema(&db)? {
            0 => migrate(&mut db)?,
            SCHEMA_VERSION => (),
            _ => return Err(Failure::SchemaUnsupported),
        }
        let count: u32 = db
            .query_row("SELECT count(*) FROM database_metadata", [], |row| {
                row.get(0)
            })
            .map_err(|_| Failure::DatabaseInvalid)?;
        if count == 0 {
            let recovery = random_key()?;
            let tx = db.transaction().map_err(|_| Failure::OperationFailed)?;
            tx.execute(
                "INSERT INTO database_metadata VALUES (1,?,?,?,'sqlcipher-4','random-hex-v1',?,0)",
                rusqlite::params![
                    hex(random_key()?.as_slice()),
                    hex(random_key()?.as_slice()),
                    hex(random_key()?.as_slice()),
                    recovery.as_slice()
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
        drop(db);
        verify_file(&stage)?;
        if connect(&stage, &*random_key()?).is_ok() {
            return Err(Failure::EncryptionUnavailable);
        }
        fs::rename(&stage, &final_path).map_err(|_| Failure::StorageUnavailable)?;
        #[cfg(unix)]
        File::open(&self.directory)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| Failure::StorageUnavailable)?;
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
        Ok(Zeroizing::new(hex(&key)))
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
        assert_eq!(recovery.len(), 64);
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
