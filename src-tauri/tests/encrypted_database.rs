//! M1 feasibility tracer. All files and keys are synthetic and test-scoped.
use rusqlite::{Connection, OpenFlags};
use rusqlite_migration::{Migrations, M};
use std::{fs, path::Path};
use zeroize::Zeroizing;

/// SQLCipher 4 default page size.
const PAGE_SIZE: u64 = 4096;

type Key = [u8; 32];
type Result<T> = std::result::Result<T, &'static str>;

fn engine_version(database: &Connection, pragma: &str) -> Result<String> {
    let version: String = database
        .pragma_query_value(None, pragma, |row| row.get(0))
        .map_err(|_| "SQLCipher capability unavailable")?;
    if version.is_empty() {
        return Err("SQLCipher capability unavailable");
    }
    Ok(version)
}

fn connect(path: &Path, key: &Key) -> Result<Connection> {
    let database = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
        .map_err(|_| "database unavailable")?;
    database
        .key(None::<&str>, key, false)
        .map_err(|_| "key rejected")?;
    engine_version(&database, "cipher_version")?;
    engine_version(&database, "cipher_provider_version")?;
    if engine_version(&database, "cipher_provider")? != "openssl" {
        return Err("unexpected crypto provider");
    }
    database
        .query_row("SELECT count(*) FROM sqlite_schema", [], |row| {
            row.get::<_, u32>(0)
        })
        .map_err(|_| "database authentication failed")?;
    database
        .pragma_update(None, "foreign_keys", true)
        .map_err(|_| "database configuration failed")?;
    database
        .pragma_update(None, "temp_store", "MEMORY")
        .map_err(|_| "database configuration failed")?;
    Ok(database)
}

fn create_database(path: &Path, key: &Key) -> Result<Connection> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| "database already exists or cannot be created")?;
    connect(path, key)
}

fn open_database(path: &Path, key: Result<&Key>) -> Result<Connection> {
    let key = key?;
    // SQLite reads a very short file as a new database and zero-pads short reads,
    // so require whole SQLCipher pages.
    let length = fs::metadata(path)
        .map_err(|_| "database unavailable")?
        .len();
    if length < PAGE_SIZE || length % PAGE_SIZE != 0 {
        return Err("database is empty or truncated");
    }
    let database = connect(path, key)?;
    // Reads every page, so damage past the first page also stops access.
    // Its cost grows with the database; the product must measure it.
    let check = database.pragma_query_value(None, "quick_check", |row| row.get::<_, String>(0));
    if !matches!(check.as_deref(), Ok("ok")) {
        return Err("database is inconsistent");
    }
    Ok(database)
}

fn migrate(database: &mut Connection, version: usize) -> Result<()> {
    let migrations = Migrations::new(vec![
        M::up("CREATE TABLE fixture(id INTEGER PRIMARY KEY, value TEXT NOT NULL);"),
        M::up("CREATE TABLE fixture_child(id INTEGER PRIMARY KEY, parent INTEGER NOT NULL REFERENCES fixture(id));"),
    ]);
    let current: u32 = database
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| "schema version unavailable")?;
    if current as usize > version {
        return Err("schema newer than supported");
    }
    migrations
        .to_version(database, version)
        .map_err(|_| "migration failed")
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

#[test]
fn encrypted_database_reopens_with_the_same_key() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("synthetic.db");
    let mut key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).unwrap();
    let mut database = create_database(&path, &key).unwrap();
    println!(
        "SQLCipher: {}",
        engine_version(&database, "cipher_version").unwrap()
    );
    println!(
        "Crypto provider: {} {}",
        engine_version(&database, "cipher_provider").unwrap(),
        engine_version(&database, "cipher_provider_version").unwrap()
    );
    println!("SQLite: {}", rusqlite::version());
    migrate(&mut database, 1).unwrap();
    database
        .execute("INSERT INTO fixture(value) VALUES ('synthetic-record')", [])
        .unwrap();
    drop(database);
    let database = open_database(&path, Ok(&key)).unwrap();
    let value: String = database
        .query_row("SELECT value FROM fixture", [], |row| row.get(0))
        .unwrap();
    assert_eq!(value, "synthetic-record");
}

#[test]
fn protected_database_rejects_invalid_keys_and_plaintext_without_replacement() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("synthetic.db");
    let mut key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).unwrap();
    let mut database = create_database(&path, &key).unwrap();
    migrate(&mut database, 1).unwrap();
    database.pragma_update(None, "journal_mode", "WAL").unwrap();
    let value = "synthetic-unique-record-7462901";
    database
        .execute("INSERT INTO fixture(value) VALUES (?)", [value])
        .unwrap();
    for suffix in ["synthetic.db", "synthetic.db-wal", "synthetic.db-shm"] {
        let bytes = fs::read(directory.path().join(suffix)).unwrap();
        assert!(!contains(&bytes, value.as_bytes()));
        assert!(!contains(&bytes, key.as_slice()));
        assert!(!bytes.starts_with(b"SQLite format 3\0"));
    }
    drop(database);
    let before = fs::read(&path).unwrap();
    // Without any key the engine cannot read the file: it is not stored as plaintext.
    let unkeyed = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert!(unkeyed
        .query_row("SELECT count(*) FROM sqlite_schema", [], |row| row
            .get::<_, u32>(0))
        .is_err());
    drop(unkeyed);
    let mut wrong_key = Zeroizing::new(*key);
    wrong_key[0] ^= 1;
    assert_eq!(
        open_database(&path, Ok(&wrong_key)).err(),
        Some("database authentication failed")
    );
    assert!(create_database(&path, &key).is_err());
    assert!(before == fs::read(&path).unwrap());

    let plaintext = directory.path().join("unencrypted.db");
    let ordinary = Connection::open(&plaintext).unwrap();
    ordinary
        .execute("CREATE TABLE fixture(value TEXT);", [])
        .unwrap();
    ordinary
        .execute("INSERT INTO fixture(value) VALUES (?)", [value])
        .unwrap();
    drop(ordinary);
    let before = fs::read(&plaintext).unwrap();
    assert!(before.starts_with(b"SQLite format 3\0"));
    assert!(contains(&before, value.as_bytes()));
    assert!(open_database(&plaintext, Ok(&key)).is_err());
    assert!(before == fs::read(&plaintext).unwrap());
    let missing = directory.path().join("missing.db");
    assert!(open_database(&missing, Ok(&key)).is_err());
    assert!(!missing.exists());
}

#[test]
fn damaged_or_truncated_database_is_rejected_without_modification() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("damaged.db");
    let mut key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).unwrap();
    let mut database = create_database(&path, &key).unwrap();
    migrate(&mut database, 1).unwrap();
    drop(database);
    let intact = fs::read(&path).unwrap();
    let mut tampered = intact.clone();
    tampered[100] ^= 1;
    for damaged in [
        Vec::new(),
        intact[..1].to_vec(),
        intact[..100].to_vec(),
        intact[..512].to_vec(),
        intact[..4096].to_vec(),
        intact[..intact.len() - 1].to_vec(),
        tampered,
    ] {
        fs::write(&path, &damaged).unwrap();
        let outcome = open_database(&path, Ok(&key)).map(drop);
        assert!(outcome.is_err(), "accepted {} bytes", damaged.len());
        assert!(fs::read(&path).unwrap() == damaged);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}

#[test]
fn rollback_journal_and_temporary_storage_stay_protected() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("journal.db");
    let mut key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).unwrap();
    let mut database = create_database(&path, &key).unwrap();
    migrate(&mut database, 1).unwrap();
    // 2 is MEMORY: sorts and temporary tables never reach a file.
    assert_eq!(
        database
            .pragma_query_value(None, "temp_store", |row| row.get::<_, u32>(0))
            .unwrap(),
        2
    );
    let value = "synthetic-journal-record-5183047";
    for _ in 0..500 {
        database
            .execute("INSERT INTO fixture(value) VALUES (?)", [value])
            .unwrap();
    }
    database
        .pragma_update(None, "journal_mode", "DELETE")
        .unwrap();
    database.pragma_update(None, "cache_size", 1).unwrap();
    let transaction = database.transaction().unwrap();
    transaction
        .execute("UPDATE fixture SET value = value || '-changed'", [])
        .unwrap();
    let journal = fs::read(directory.path().join("journal.db-journal")).unwrap();
    assert!(journal.len() as u64 > PAGE_SIZE);
    for bytes in [journal, fs::read(&path).unwrap()] {
        assert!(!contains(&bytes, value.as_bytes()));
        assert!(!contains(&bytes, key.as_slice()));
    }
}

#[test]
fn failures_and_engine_logs_do_not_disclose_secrets() {
    let directory = tempfile::tempdir().unwrap();
    let mut key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).unwrap();
    let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
    // A child process, so that everything the engine writes can be captured.
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "diagnostics_probe", "--nocapture"])
        .env("DUKKANA_FEASIBILITY_KEY", &hex)
        .env("DUKKANA_FEASIBILITY_DIRECTORY", directory.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let mut bytes = output.stdout;
    bytes.extend(output.stderr);
    let text = String::from_utf8_lossy(&bytes).to_lowercase();
    // Both our errors and the engine's own log must be in the capture.
    assert!(text.contains("database authentication failed"));
    assert!(text.contains("migration failed"));
    assert!(text.contains("sqlcipher_"));
    assert!(!contains(&bytes, key.as_slice()));
    assert!(!text.contains(&hex));
    assert!(!text.contains(&format!("{:?}", key.as_slice())));
    assert!(!text.contains("synthetic-diagnostic-record"));
}

#[test]
#[ignore = "invoked only by the diagnostics test"]
fn diagnostics_probe() {
    let hex = std::env::var("DUKKANA_FEASIBILITY_KEY").expect("missing synthetic key");
    let directory = std::env::var_os("DUKKANA_FEASIBILITY_DIRECTORY").expect("missing directory");
    let directory = Path::new(&directory);
    let mut key = Zeroizing::new([0; 32]);
    for (index, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap();
    }
    // DEBUG exercises engine diagnostics without triggering SQLCipher 4.20.0's TRACE-level SIGSEGV.
    let logger = Connection::open_in_memory().unwrap();
    logger.pragma_update(None, "cipher_log", "stderr").unwrap();
    logger
        .pragma_update(None, "cipher_log_level", "DEBUG")
        .unwrap();

    let path = directory.join("diagnostics.db");
    let mut database = create_database(&path, &key).unwrap();
    migrate(&mut database, 1).unwrap();
    // The existing table makes the first migration of this list fail when rerun.
    database
        .execute(
            "INSERT INTO fixture(value) VALUES ('synthetic-diagnostic-record')",
            [],
        )
        .unwrap();
    database.pragma_update(None, "user_version", 0).unwrap();
    println!("{:?}", migrate(&mut database, 2));
    drop(database);
    let mut wrong_key = Zeroizing::new(*key);
    wrong_key[0] ^= 1;
    println!("{:?}", open_database(&path, Ok(&wrong_key)).err());
    let plaintext = directory.join("plaintext.db");
    Connection::open(&plaintext)
        .unwrap()
        .execute("CREATE TABLE fixture(value TEXT)", [])
        .unwrap();
    println!("{:?}", open_database(&plaintext, Ok(&key)).err());
    println!(
        "{:?}",
        open_database(&directory.join("missing.db"), Ok(&key)).err()
    );
}

#[test]
fn encrypted_migration_preserves_records_and_rolls_back_failed_writes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("migration.db");
    let mut key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).unwrap();
    let mut database = create_database(&path, &key).unwrap();
    migrate(&mut database, 1).unwrap();
    database
        .execute("INSERT INTO fixture(id, value) VALUES (1, 'first')", [])
        .unwrap();
    drop(database);
    let mut database = open_database(&path, Ok(&key)).unwrap();
    migrate(&mut database, 2).unwrap();
    assert!(migrate(&mut database, 1).is_err());
    let broken_migration = Migrations::new(vec![
        M::up("CREATE TABLE fixture(id INTEGER PRIMARY KEY, value TEXT NOT NULL);"),
        M::up("CREATE TABLE fixture_child(id INTEGER PRIMARY KEY, parent INTEGER NOT NULL REFERENCES fixture(id));"),
        M::up("INSERT INTO fixture(id, value) VALUES (3, 'partial migration'); INSERT INTO nonexistent_table VALUES (1);"),
    ]);
    assert!(broken_migration.to_latest(&mut database).is_err());
    {
        let transaction = database.transaction().unwrap();
        transaction
            .execute("INSERT INTO fixture(id, value) VALUES (2, 'partial')", [])
            .unwrap();
        assert!(transaction
            .execute("INSERT INTO fixture_child(parent) VALUES (999)", [])
            .is_err());
    }
    drop(database);
    let database = open_database(&path, Ok(&key)).unwrap();
    assert_eq!(
        database
            .query_row("SELECT count(*) FROM fixture", [], |row| row
                .get::<_, u32>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        database
            .query_row("SELECT value FROM fixture WHERE id=1", [], |row| row
                .get::<_, String>(0))
            .unwrap(),
        "first"
    );
    assert_eq!(
        database
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        2
    );
    assert_eq!(
        database
            .pragma_query_value(None, "integrity_check", |row| row.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
}

#[cfg(target_os = "macos")]
mod keychain {
    use super::*;
    use security_framework::os::macos::keychain::SecKeychain;
    use security_framework::passwords::{
        delete_generic_password, get_generic_password, set_generic_password,
    };

    const SERVICE: &str = "Dukkana.M1.Feasibility";
    static KEYCHAIN_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    struct Entry(String);
    impl Drop for Entry {
        fn drop(&mut self) {
            let _ = delete_generic_password(SERVICE, &self.0);
        }
    }

    fn load_key(account: &str) -> Result<Zeroizing<Key>> {
        let bytes = Zeroizing::new(get_generic_password(SERVICE, account).map_err(|error| {
            match error.code() {
                -25300 => "key missing",
                // Authentication failed, interaction not allowed, or cancelled.
                -25293 | -25308 | -128 => "key denied",
                _ => "key store unavailable",
            }
        })?);
        let key = bytes.as_slice().try_into().map_err(|_| "key invalid")?;
        Ok(Zeroizing::new(key))
    }

    fn open_with_stored_key(path: &Path, account: &str) -> Result<Connection> {
        let key = load_key(account);
        open_database(path, key.as_ref().map(|key| &**key).map_err(|error| *error))
    }

    fn stored_value(database: &Connection) -> String {
        database
            .query_row("SELECT value FROM fixture", [], |row| row.get(0))
            .unwrap()
    }

    /// Runs another copy of this test binary and returns what it could open.
    fn probe(binary: &Path, account: &str, path: &Path) -> String {
        let mut child = std::process::Command::new(binary)
            .args([
                "--ignored",
                "--exact",
                "keychain::keychain_probe",
                "--nocapture",
            ])
            .env("DUKKANA_FEASIBILITY_ACCOUNT", account)
            .env("DUKKANA_FEASIBILITY_DATABASE", path)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("could not run probe binary");
        let started = std::time::Instant::now();
        while child.try_wait().unwrap().is_none() {
            if started.elapsed() > std::time::Duration::from_secs(15) {
                child.kill().unwrap();
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let output = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .find_map(|line| line.split_once("KEYCHAIN_PROBE=").map(|(_, value)| value))
            .unwrap_or("no result")
            .to_owned()
    }

    pub(super) fn reprotect(path: &Path, key: &Key) -> Result<()> {
        let _lock = KEYCHAIN_TEST_LOCK.lock().unwrap();
        let _no_interaction = SecKeychain::disable_user_interaction()
            .map_err(|_| "Keychain interaction control unavailable")?;
        let directory = tempfile::tempdir().map_err(|_| "temporary directory unavailable")?;
        let account = directory
            .path()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        if load_key(&account).err() != Some("key missing") {
            return Err("target key store is not fresh");
        }
        set_generic_password(SERVICE, &account, key).map_err(|_| "Keychain write failed")?;
        let entry = Entry(account);
        let database = open_with_stored_key(path, &entry.0)?;
        portable::verify_restored(&database)
    }

    #[test]
    fn native_keychain_round_trip() {
        let _lock = KEYCHAIN_TEST_LOCK.lock().unwrap();
        let _no_interaction = SecKeychain::disable_user_interaction()
            .expect("Keychain interaction control unavailable");
        let directory = tempfile::tempdir().unwrap();
        let account = directory
            .path()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let mut key = Zeroizing::new([0; 32]);
        getrandom::fill(key.as_mut()).unwrap();
        assert_eq!(load_key(&account).err(), Some("key missing"));
        set_generic_password(SERVICE, &account, key.as_ref()).expect("Keychain write unavailable");
        let entry = Entry(account);
        let path = directory.path().join("keychain.db");
        let mut database = create_database(&path, &key).unwrap();
        migrate(&mut database, 1).unwrap();
        database
            .execute("INSERT INTO fixture(value) VALUES ('keychain-record')", [])
            .unwrap();
        drop(database);
        assert!(load_key(&entry.0).unwrap().as_slice() == key.as_slice());
        let database = open_with_stored_key(&path, &entry.0).unwrap();
        assert_eq!(stored_value(&database), "keychain-record");
        drop(database);
        let before = fs::read(&path).unwrap();

        // Control: an identical copy at a new path must still have access.
        let copy = directory.path().join("copied-test-binary");
        fs::copy(std::env::current_exe().unwrap(), &copy).unwrap();
        assert_eq!(probe(&copy, &entry.0, &path), "ok");

        // An ad-hoc signed copy with a changed signing identifier exercises an early
        // continuity risk. A production-signed application update remains a separate gate.
        let updated = directory.path().join("updated-test-binary");
        fs::copy(&copy, &updated).unwrap();
        let signed = std::process::Command::new("codesign")
            .args([
                "--force",
                "--sign",
                "-",
                "--identifier",
                "Dukkana.M1.Feasibility.Update",
            ])
            .arg(&updated)
            .output()
            .expect("codesign unavailable");
        assert!(signed.status.success(), "could not sign synthetic update");
        let outcome = probe(&updated, &entry.0, &path);
        // Only access or a key-store denial is a result; anything else is a broken probe.
        assert!(outcome == "ok" || outcome == "key denied", "{outcome}");
        println!(
            "Ad-hoc changed-identity Keychain continuity: {}",
            if outcome == "ok" {
                "passed"
            } else {
                "OPEN GATE, access denied; signing decision requires validation"
            }
        );
        assert!(before == fs::read(&path).unwrap());

        set_generic_password(SERVICE, &entry.0, &[7; 16]).expect("Keychain write unavailable");
        assert_eq!(
            open_with_stored_key(&path, &entry.0).err(),
            Some("key invalid")
        );
        delete_generic_password(SERVICE, &entry.0).expect("Keychain cleanup failed");
        assert_eq!(
            open_with_stored_key(&path, &entry.0).err(),
            Some("key missing")
        );
        assert!(before == fs::read(&path).unwrap());
    }

    #[test]
    #[ignore = "invoked only by the isolated native Keychain continuity test"]
    fn keychain_probe() {
        let account =
            std::env::var("DUKKANA_FEASIBILITY_ACCOUNT").expect("missing synthetic account");
        let _no_interaction = SecKeychain::disable_user_interaction()
            .expect("Keychain interaction control unavailable");
        let path = std::env::var_os("DUKKANA_FEASIBILITY_DATABASE")
            .expect("missing synthetic database path");
        let outcome = open_with_stored_key(Path::new(&path), &account)
            .map(|database| assert_eq!(stored_value(&database), "keychain-record"));
        println!("\nKEYCHAIN_PROBE={}", outcome.err().unwrap_or("ok"));
    }
}

#[cfg(windows)]
mod dpapi {
    use super::*;
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::{LocalFree, HLOCAL},
            Security::Cryptography::{
                CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
            },
        },
    };
    use zeroize::Zeroize;

    fn protect(data: &mut [u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len().try_into().map_err(|_| "invalid key length")?,
            pbData: data.as_mut_ptr(),
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            if encrypt {
                CryptProtectData(
                    &input,
                    PCWSTR::null(),
                    None,
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut output,
                )
            } else {
                CryptUnprotectData(
                    &input,
                    None,
                    None,
                    None,
                    None,
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut output,
                )
            }
            .map_err(|_| "DPAPI access failed")?;
            let bytes = std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize);
            let result = Zeroizing::new(bytes.to_vec());
            bytes.zeroize();
            let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
            Ok(result)
        }
    }

    fn load_key(path: &Path) -> Result<Zeroizing<Key>> {
        let mut blob = fs::read(path).map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => "key missing",
            _ => "key store unavailable",
        })?;
        let bytes = protect(&mut blob, false).map_err(|_| "key denied")?;
        let key = bytes.as_slice().try_into().map_err(|_| "key invalid")?;
        Ok(Zeroizing::new(key))
    }

    fn open_with_stored_key(path: &Path, blob: &Path) -> Result<Connection> {
        let key = load_key(blob);
        open_database(path, key.as_ref().map(|key| &**key).map_err(|error| *error))
    }

    pub(super) fn reprotect(path: &Path, key: &Key) -> Result<()> {
        let directory = tempfile::tempdir().map_err(|_| "temporary directory unavailable")?;
        let blob = directory.path().join("target-key.blob");
        if load_key(&blob).err() != Some("key missing") {
            return Err("target key store is not fresh");
        }
        let mut key = Zeroizing::new(*key);
        let protected = protect(key.as_mut(), true)?;
        fs::write(&blob, protected.as_slice()).map_err(|_| "DPAPI blob write failed")?;
        let database = open_with_stored_key(path, &blob)?;
        portable::verify_restored(&database)
    }

    #[test]
    fn native_current_user_dpapi_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("dpapi.db");
        let mut key = Zeroizing::new([0; 32]);
        getrandom::fill(key.as_mut()).unwrap();
        let protected = protect(key.as_mut(), true).unwrap();
        assert!(!contains(&protected, key.as_slice()));
        let blob = directory.path().join("protected-key.blob");
        fs::write(&blob, protected.as_slice()).unwrap();
        let mut database = create_database(&path, &key).unwrap();
        migrate(&mut database, 1).unwrap();
        database
            .execute("INSERT INTO fixture(value) VALUES ('dpapi-record')", [])
            .unwrap();
        drop(database);
        assert!(load_key(&blob).unwrap().as_slice() == key.as_slice());
        let database = open_with_stored_key(&path, &blob).unwrap();
        assert_eq!(
            database
                .query_row("SELECT value FROM fixture", [], |row| row
                    .get::<_, String>(0))
                .unwrap(),
            "dpapi-record"
        );
        drop(database);
        let before = fs::read(&path).unwrap();

        let mut tampered = protected.to_vec();
        let last = tampered.len() - 1;
        tampered[last] ^= 1;
        fs::write(&blob, &tampered).unwrap();
        assert_eq!(open_with_stored_key(&path, &blob).err(), Some("key denied"));
        fs::write(&blob, protect(&mut [7; 16], true).unwrap().as_slice()).unwrap();
        assert_eq!(
            open_with_stored_key(&path, &blob).err(),
            Some("key invalid")
        );
        fs::remove_file(&blob).unwrap();
        assert_eq!(
            open_with_stored_key(&path, &blob).err(),
            Some("key missing")
        );
        assert!(before == fs::read(&path).unwrap());
    }
}

#[test]
fn concurrent_encrypted_snapshots_preserve_committed_transactions() {
    for method in [SnapshotMethod::Export, SnapshotMethod::Online] {
        let mut result = Err("inconclusive: no writer commit during copy");
        for _ in 0..3 {
            result = compare_snapshot(method);
            if result != Err("inconclusive: no writer commit during copy") {
                break;
            }
        }
        result.unwrap();
    }
}

#[derive(Clone, Copy, Debug)]
enum SnapshotMethod {
    Export,
    Online,
}

fn snapshot(
    source: &Connection,
    path: &Path,
    key: &Key,
    method: SnapshotMethod,
    start_writer: impl FnOnce(),
) -> Result<(std::time::Instant, std::time::Instant)> {
    use rusqlite::backup::{Backup, StepResult};
    use std::time::{Duration, Instant};

    let window = match method {
        SnapshotMethod::Export => {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|_| "snapshot destination unavailable")?;
            let version: u32 = source
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .map_err(|_| "schema unavailable")?;
            source
                .execute(
                    "ATTACH DATABASE ?1 AS snapshot KEY ?2",
                    rusqlite::params![path.to_str().ok_or("invalid path")?, key.as_slice()],
                )
                .map_err(|_| "attach failed")?;
            start_writer();
            let started = Instant::now();
            let copy = source.query_row("SELECT sqlcipher_export('snapshot')", [], |_| Ok(()));
            let finished = Instant::now();
            let result =
                copy.and_then(|()| source.pragma_update(Some("snapshot"), "user_version", version));
            let detach = source.execute_batch("DETACH DATABASE snapshot");
            result.and(detach).map_err(|_| "export failed")?;
            (started, finished)
        }
        SnapshotMethod::Online => {
            let mut target = create_database(path, key)?;
            let backup = Backup::new(source, &mut target).map_err(|_| "backup setup failed")?;
            start_writer();
            let started = Instant::now();
            let deadline = started + Duration::from_secs(15);
            loop {
                match backup.step(32).map_err(|_| "backup step failed")? {
                    StepResult::Done => break,
                    StepResult::More | StepResult::Busy | StepResult::Locked => (),
                    _ => return Err("unexpected backup state"),
                }
                if Instant::now() >= deadline {
                    return Err("backup deadline exceeded");
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            (started, Instant::now())
        }
    };
    Ok(window)
}

fn compare_snapshot(method: SnapshotMethod) -> Result<()> {
    use std::{
        sync::mpsc,
        time::{Duration, Instant},
    };
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("source.db");
    let destination = directory.path().join("snapshot.db");
    let mut key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).unwrap();
    let mut source = create_database(&path, &key)?;
    migrate(&mut source, 2)?;
    source.pragma_update(None, "journal_mode", "WAL").unwrap();
    source.execute_batch("BEGIN; WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<256) INSERT INTO fixture SELECT i, 'synthetic-marker' || hex(zeroblob(2048)) FROM n; INSERT INTO fixture_child SELECT id, id FROM fixture; COMMIT;").unwrap();
    let mut writer_connection = connect(&path, &key)?;
    writer_connection
        .busy_timeout(Duration::from_secs(5))
        .unwrap();
    let (ready_tx, ready_rx) = mpsc::sync_channel(1);
    let (start_tx, start_rx) = mpsc::sync_channel(1);
    let (window, commits) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || -> Result<Vec<Instant>> {
            ready_tx.send(()).map_err(|_| "writer cancelled")?;
            start_rx
                .recv_timeout(Duration::from_secs(15))
                .map_err(|_| "writer start timed out")?;
            let mut commits = Vec::new();
            for id in 257..=296 {
                let tx = writer_connection
                    .transaction()
                    .map_err(|_| "writer transaction failed")?;
                tx.execute("INSERT INTO fixture VALUES (?1, 'synthetic-marker')", [id])
                    .map_err(|_| "writer insert failed")?;
                tx.execute("INSERT INTO fixture_child VALUES (?1, ?1)", [id])
                    .map_err(|_| "writer insert failed")?;
                tx.commit().map_err(|_| "writer commit failed")?;
                commits.push(Instant::now());
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(commits)
        });
        ready_rx
            .recv_timeout(Duration::from_secs(15))
            .map_err(|_| "writer readiness timed out")?;
        // Signal only after ATTACH or Backup::new has completed. This excludes key/setup
        // time and counts only commits observed inside the measured copy call window.
        let window = snapshot(&source, &destination, &key, method, move || {
            let _ = start_tx.send(());
        });
        let commits = writer.join().map_err(|_| "writer panicked")?;
        Ok::<_, &'static str>((window?, commits?))
    })?;
    let overlaps = commits
        .iter()
        .filter(|&&commit| commit >= window.0 && commit <= window.1)
        .count();
    println!(
        "{method:?}: copy {:?}, commits inside copy window {overlaps}, writer count capped at 40",
        window.1 - window.0
    );
    let restored = open_database(&destination, Ok(&key))?;
    let version: u32 = restored
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 2);
    let (count, children, min, max): (u32, u32, u32, u32) = restored.query_row("SELECT (SELECT count(*) FROM fixture), (SELECT count(*) FROM fixture_child), (SELECT min(id) FROM fixture), (SELECT max(id) FROM fixture)", [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))).unwrap();
    assert!((256..=296).contains(&count));
    assert_eq!(count, children);
    assert_eq!(min, 1);
    assert_eq!(count, max);
    let violations: u32 = restored
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(violations, 0);
    let mismatches: u32 = restored.query_row("SELECT count(*) FROM fixture LEFT JOIN fixture_child USING(id) WHERE fixture_child.id IS NULL OR fixture_child.parent != fixture.id OR fixture.value != CASE WHEN fixture.id <= 256 THEN 'synthetic-marker' || hex(zeroblob(2048)) ELSE 'synthetic-marker' END", [], |row| row.get(0)).unwrap();
    assert_eq!(mismatches, 0);
    assert_eq!(
        source
            .query_row("SELECT count(*) FROM fixture", [], |row| row
                .get::<_, u32>(0))
            .unwrap(),
        296
    );
    let integrity: String = restored
        .pragma_query_value(None, "integrity_check", |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
    let mut cipher_check = restored.prepare("PRAGMA cipher_integrity_check").unwrap();
    assert!(cipher_check.query([]).unwrap().next().unwrap().is_none());
    drop(cipher_check);
    drop(restored);
    let bytes = fs::read(&destination).unwrap();
    for entry in fs::read_dir(directory.path()).unwrap() {
        let artifact = fs::read(entry.unwrap().path()).unwrap();
        assert!(!contains(&artifact, b"SQLite format 3"));
        assert!(!contains(&artifact, b"synthetic-marker"));
        assert!(!contains(&artifact, key.as_slice()));
    }
    assert!(open_database(&destination, Ok(&[0; 32])).is_err());
    println!(
        "{method:?}: validated {count} rows and {} encrypted bytes",
        bytes.len()
    );
    if overlaps == 0 {
        return Err("inconclusive: no writer commit during copy");
    }
    Ok(())
}

#[test]
fn portable_backup_rejects_invalid_input_before_reprotection() {
    portable::round_trip();
}

mod portable {
    use super::*;
    use age::{secrecy::ExposeSecret, x25519::Identity};
    use std::io::{Read, Write};

    const FORMAT: &[u8; 8] = b"DUKTEST1";
    const MAX_DATABASE: u64 = 16 * 1024 * 1024;
    const MAX_ARCHIVE: u64 = MAX_DATABASE + 64 * 1024;
    const MAX_IDENTITY: u64 = 256;

    // Prototype payload only: authenticated age body contains version, byte length,
    // database key and the still-encrypted SQLCipher snapshot. No raw key file.
    fn encode(path: &Path, key: &Key, identity: &Identity, format: &[u8; 8]) -> Result<Vec<u8>> {
        let recipient = identity.to_public();
        let encryptor =
            age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
                .map_err(|_| "age recipient rejected")?;
        let mut output = Vec::new();
        let mut writer = encryptor
            .wrap_output(&mut output)
            .map_err(|_| "age header failed")?;
        let file = fs::File::open(path).map_err(|_| "snapshot unavailable")?;
        let length = file.metadata().map_err(|_| "snapshot unavailable")?.len();
        if length > MAX_DATABASE {
            return Err("snapshot too large");
        }
        writer
            .write_all(format)
            .and_then(|()| writer.write_all(&length.to_le_bytes()))
            .and_then(|()| writer.write_all(key))
            .map_err(|_| "age write failed")?;
        std::io::copy(&mut file.take(length), &mut writer).map_err(|_| "age write failed")?;
        writer.finish().map_err(|_| "age finalization failed")?;
        Ok(output)
    }

    fn decode(bytes: &[u8], identity: &Identity, path: &Path) -> Result<Zeroizing<Key>> {
        if bytes.len() as u64 > MAX_ARCHIVE {
            return Err("backup too large");
        }
        let decryptor = age::Decryptor::new(bytes).map_err(|_| "age format rejected")?;
        let mut reader = decryptor
            .decrypt(std::iter::once(identity as &dyn age::Identity))
            .map_err(|_| "recovery rejected")?;
        let mut format = [0; 8];
        let mut length = [0; 8];
        let mut key = Zeroizing::new([0; 32]);
        reader
            .read_exact(&mut format)
            .and_then(|()| reader.read_exact(&mut length))
            .and_then(|()| reader.read_exact(key.as_mut()))
            .map_err(|_| "age payload invalid")?;
        let length = u64::from_le_bytes(length);
        if &format != FORMAT || !(PAGE_SIZE..=MAX_DATABASE).contains(&length) {
            return Err("payload version or length unsupported");
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|_| "stage unavailable")?;
        let copied = std::io::copy(&mut reader.by_ref().take(length), &mut file)
            .map_err(|_| "age payload invalid")?;
        // Read to EOF to authenticate the final chunk and reject extra payload bytes.
        if copied != length || reader.read(&mut [0]).map_err(|_| "age payload invalid")? != 0 {
            return Err("payload length mismatch");
        }
        drop(file);
        validate_candidate(path, &key)?;
        Ok(key)
    }

    fn validate_candidate(path: &Path, key: &Key) -> Result<()> {
        let mut database = open_database(path, Ok(key))?;
        // Verify every encrypted page, including pages not reached by quick_check,
        // before a migration could rewrite them.
        {
            let mut check = database
                .prepare("PRAGMA cipher_integrity_check")
                .map_err(|_| "database is inconsistent")?;
            if check
                .query([])
                .map_err(|_| "database is inconsistent")?
                .next()
                .map_err(|_| "database is inconsistent")?
                .is_some()
            {
                return Err("database is inconsistent");
            }
        }
        migrate(&mut database, 2)?;
        verify_restored(&database)
    }

    pub(super) fn verify_restored(database: &Connection) -> Result<()> {
        let version: u32 = database
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|_| "schema unavailable")?;
        if version != 2 {
            return Err("restored schema mismatch");
        }
        // Compare the complete fixture schema (including column types, nullability,
        // primary and foreign keys); reject additional application schema objects.
        let mut schema = database
            .prepare("SELECT name, sql FROM sqlite_schema ORDER BY name")
            .map_err(|_| "restored schema mismatch")?;
        let actual: Vec<(String, String)> = schema
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(|_| "restored schema mismatch")?
            .collect::<rusqlite::Result<_>>()
            .map_err(|_| "restored schema mismatch")?;
        let expected = [
            ("fixture".to_owned(), "CREATE TABLE fixture(id INTEGER PRIMARY KEY, value TEXT NOT NULL)".to_owned()),
            ("fixture_child".to_owned(), "CREATE TABLE fixture_child(id INTEGER PRIMARY KEY, parent INTEGER NOT NULL REFERENCES fixture(id))".to_owned()),
        ];
        if actual != expected {
            return Err("restored schema mismatch");
        }
        let violations: u32 = database
            .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |row| {
                row.get(0)
            })
            .map_err(|_| "restored foreign keys invalid")?;
        if violations != 0 {
            return Err("restored foreign keys invalid");
        }
        let (count, id, value): (u32, u32, String) = database
            .query_row(
                "SELECT count(*), min(id), min(value) FROM fixture",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(|_| "fixture mismatch")?;
        let children: u32 = database
            .query_row("SELECT count(*) FROM fixture_child", [], |row| row.get(0))
            .map_err(|_| "fixture mismatch")?;
        if count != 1
            || id != 1
            || value != format!("portable-synthetic-record{}", "0".repeat(80_000))
            || children != 0
        {
            return Err("fixture mismatch");
        }
        Ok(())
    }

    fn restore(bytes: &[u8], identity: &Identity) -> Result<()> {
        let stage = tempfile::tempdir().map_err(|_| "stage unavailable")?;
        let path = stage.path().join("candidate.db");
        let key = decode(bytes, identity, &path)?;
        #[cfg(target_os = "macos")]
        keychain::reprotect(&path, &key)?;
        #[cfg(windows)]
        dpapi::reprotect(&path, &key)?;
        #[cfg(not(any(target_os = "macos", windows)))]
        return Err("native key store unsupported");
        let encrypted = fs::read(&path).map_err(|_| "stage unavailable")?;
        assert!(!contains(&encrypted, b"portable-synthetic-record"));
        assert!(!contains(&encrypted, b"SQLite format 3"));
        Ok(())
    }

    fn read_bounded(path: &Path, limit: u64, overflow: &'static str) -> Result<Zeroizing<Vec<u8>>> {
        let mut bytes = Zeroizing::new(Vec::new());
        fs::File::open(path)
            .map_err(|_| "import file unavailable")?
            .take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "import read failed")?;
        if bytes.len() as u64 > limit {
            return Err(overflow);
        }
        Ok(bytes)
    }

    mod official {
        use super::*;
        use std::{
            ffi::OsStr,
            process::{Command, Stdio},
            sync::mpsc,
            thread,
            time::{Duration, Instant},
        };

        // Only explicitly provisioned, independently verified release binaries.
        // No search of PATH, inherited environment, shell, or stderr diagnostics.
        fn run(
            binary: &Path,
            args: &[&OsStr],
            input: &[u8],
            limit: u64,
        ) -> Result<Zeroizing<Vec<u8>>> {
            run_with_timeout(binary, args, input, limit, Duration::from_secs(30))
        }

        fn run_with_timeout(
            binary: &Path,
            args: &[&OsStr],
            input: &[u8],
            limit: u64,
            timeout: Duration,
        ) -> Result<Zeroizing<Vec<u8>>> {
            if !binary.is_absolute() || input.len() as u64 > MAX_ARCHIVE {
                return Err("helper path or input rejected");
            }
            let mut child = Command::new(binary)
                .args(args)
                .env_clear()
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| "helper unavailable")?;
            let mut stdin = child.stdin.take().unwrap();
            let stdout = child.stdout.take().unwrap();
            let input = Zeroizing::new(input.to_vec());
            let (written_tx, written_rx) = mpsc::channel();
            let (output_tx, output_rx) = mpsc::channel();
            // Own the bounded buffers so a descendant retaining a pipe cannot
            // force a scoped-thread join after the direct child exits. On timeout
            // these workers may survive until the inherited pipe closes.
            thread::spawn(move || {
                let result = stdin.write_all(&input);
                drop(stdin);
                let _ = written_tx.send(result);
            });
            thread::spawn(move || {
                let result = (|| {
                    let mut output = Zeroizing::new(Vec::new());
                    stdout
                        .take(limit + 1)
                        .read_to_end(&mut output)
                        .map_err(|_| "helper read failed")?;
                    if output.len() as u64 > limit {
                        return Err("helper output too large");
                    }
                    Ok(output)
                })();
                let _ = output_tx.send(result);
            });
            let deadline = Instant::now() + timeout;
            let status = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break status,
                    Ok(None) if Instant::now() < deadline => {
                        thread::sleep(Duration::from_millis(10))
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err("helper timeout or wait failed");
                    }
                }
            };
            let written = written_rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|_| "helper I/O deadline exceeded")?;
            let output = output_rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|_| "helper I/O deadline exceeded")??;
            if !status.success() || written.is_err() {
                return Err("helper failed");
            }
            Ok(output)
        }

        fn identity_valid(identity: &[u8]) -> bool {
            // One native identity, never a plugin, SSH, encrypted identity file,
            // comment list or second identity. The CLI validates the checksum.
            ((identity.len() == 77 && identity.starts_with(b"AGE-SECRET-KEY-PQ-1"))
                || (identity.len() == 74 && identity.starts_with(b"AGE-SECRET-KEY-1")))
                && identity
                    .iter()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'-')
        }

        fn generate(keygen: &Path) -> Result<Zeroizing<Vec<u8>>> {
            let output = run(keygen, &[], &[], 4096)?;
            let identity = output
                .split(|byte| *byte == b'\n')
                .find(|line| identity_valid(line))
                .ok_or("native identity missing")?;
            Ok(Zeroizing::new(identity.to_vec()))
        }

        fn recipient(keygen: &Path, identity: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
            if !identity_valid(identity) {
                return Err("native identity required");
            }
            run(keygen, &[OsStr::new("-y")], identity, 4096)
        }

        fn encrypt(age: &Path, recipient: &[u8], payload: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
            let recipient = std::str::from_utf8(recipient)
                .map_err(|_| "recipient rejected")?
                .trim_end();
            // Native age recipients only; no plugins, SSH or recipient files.
            let encoded = match recipient.len() {
                1959 => recipient.strip_prefix("age1pq1"),
                62 => recipient.strip_prefix("age1"),
                _ => None,
            }
            .ok_or("recipient rejected")?;
            if !encoded
                .bytes()
                .all(|byte| b"qpzry9x8gf2tvdw0s3jn54khce6mua7l".contains(&byte))
            {
                return Err("recipient rejected");
            }
            // The public recipient is not a secret. The payload, including its database key, is stdin.
            run(
                age,
                &[OsStr::new("-e"), OsStr::new("-r"), OsStr::new(recipient)],
                payload,
                MAX_ARCHIVE,
            )
        }

        fn decrypt(
            age: &Path,
            identity: &[u8],
            archive: &[u8],
            directory: &Path,
        ) -> Result<Zeroizing<Vec<u8>>> {
            if !identity_valid(identity) || archive.len() as u64 > MAX_ARCHIVE {
                return Err("recovery input rejected");
            }
            // The CLI needs separate streams for identity and ciphertext. Only
            // ciphertext enters a temporary file, created exclusively and removed on drop.
            let mut encrypted = tempfile::NamedTempFile::new_in(directory)
                .map_err(|_| "ciphertext stage unavailable")?;
            encrypted
                .write_all(archive)
                .map_err(|_| "ciphertext stage failed")?;
            encrypted.flush().map_err(|_| "ciphertext stage failed")?;
            run(
                age,
                &[
                    OsStr::new("-d"),
                    OsStr::new("-i"),
                    OsStr::new("-"),
                    encrypted.path().as_os_str(),
                ],
                identity,
                MAX_DATABASE + 48,
            )
        }

        fn payload(path: &Path, key: &Key) -> Result<Zeroizing<Vec<u8>>> {
            let database = read_bounded(path, MAX_DATABASE, "snapshot too large")?;
            let mut payload = Zeroizing::new(Vec::with_capacity(database.len() + 48));
            payload.extend_from_slice(FORMAT);
            payload.extend_from_slice(&(database.len() as u64).to_le_bytes());
            payload.extend_from_slice(key);
            payload.extend_from_slice(&database);
            Ok(payload)
        }

        fn restore(age: &Path, identity: &[u8], archive: &[u8], directory: &Path) -> Result<()> {
            let stage = tempfile::tempdir_in(directory).map_err(|_| "stage unavailable")?;
            // A successful exit is essential: age may emit authenticated early
            // chunks before detecting a corrupt final chunk. No stage DB or key-store
            // operation occurs until the whole process succeeds.
            let body = decrypt(age, identity, archive, stage.path())?;
            if body.len() < 48 || &body[..8] != FORMAT {
                return Err("payload version or length unsupported");
            }
            let length = u64::from_le_bytes(body[8..16].try_into().unwrap());
            if !(PAGE_SIZE..=MAX_DATABASE).contains(&length) || body.len() as u64 != length + 48 {
                return Err("payload version or length unsupported");
            }
            let key = Zeroizing::new(Key::try_from(&body[16..48]).unwrap());
            let path = stage.path().join("candidate.db");
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .and_then(|mut file| file.write_all(&body[48..]))
                .map_err(|_| "stage unavailable")?;
            validate_candidate(&path, &key)?;
            #[cfg(target_os = "macos")]
            keychain::reprotect(&path, &key)?;
            #[cfg(windows)]
            dpapi::reprotect(&path, &key)?;
            #[cfg(not(any(target_os = "macos", windows)))]
            return Err("native key store unsupported");
            Ok(())
        }

        // Build a tiny synthetic fault injector with the installed Rust toolchain.
        // It forwards only to the already verified age executable. No keys or
        // payloads are compiled in or written to disk.
        fn fault_helper(directory: &Path, age: &Path) -> std::path::PathBuf {
            let source = directory.join("fault-helper.rs");
            let binary = directory.join(if cfg!(windows) {
                "fault-helper.exe"
            } else {
                "fault-helper"
            });
            fs::write(&source, r#"
use std::{process::{Command, Stdio}, time::Duration};
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.first().and_then(|arg| arg.to_str()) {
        Some("stall") => std::thread::sleep(Duration::from_secs(5)),
        Some("inherit") => {
            Command::new(std::env::current_exe().unwrap()).arg("stall")
                .stdin(Stdio::inherit()).stdout(Stdio::inherit()).stderr(Stdio::null()).spawn().unwrap();
        }
        Some("-d") => {
            let status = Command::new(env!("VERIFIED_AGE_FOR_FAULT_TEST"))
                .args(args).stdin(Stdio::inherit()).stdout(Stdio::inherit()).stderr(Stdio::null()).status().unwrap();
            std::process::exit(if status.success() { 23 } else { 24 });
        }
        _ => std::process::exit(25),
    }
}
"#).unwrap();
            let result = Command::new("rustc")
                .arg(&source)
                .arg("-o")
                .arg(&binary)
                .env("VERIFIED_AGE_FOR_FAULT_TEST", age)
                .status()
                .unwrap();
            assert!(result.success(), "could not compile synthetic fault helper");
            binary
        }

        pub(super) fn exercise() {
            let age = std::path::PathBuf::from(
                std::env::var_os("DUKKANA_VERIFIED_AGE").expect("verified age path required"),
            );
            let keygen = age.with_file_name(if cfg!(windows) {
                "age-keygen.exe"
            } else {
                "age-keygen"
            });
            for binary in [&age, &keygen] {
                let version = run(binary, &[OsStr::new("--version")], &[], 64).unwrap();
                assert!(version.as_slice() == b"v1.4.0\n" || version.as_slice() == b"v1.4.0\r\n");
            }
            let identity = generate(&keygen).unwrap();
            assert!(identity.starts_with(b"AGE-SECRET-KEY-PQ-1"));
            assert!(std::str::from_utf8(&identity)
                .unwrap()
                .parse::<Identity>()
                .is_err());
            let public = recipient(&keygen, &identity).unwrap();
            assert!(public.starts_with(b"age1pq1"));
            let directory = tempfile::tempdir().unwrap();
            let staging = tempfile::tempdir().unwrap();
            let path = directory.path().join("source.db");
            let mut key = Zeroizing::new([0; 32]);
            getrandom::fill(key.as_mut()).unwrap();
            let mut database = create_database(&path, &key).unwrap();
            migrate(&mut database, 1).unwrap();
            database.execute("INSERT INTO fixture(value) VALUES ('portable-synthetic-record' || hex(zeroblob(40000)))", []).unwrap();
            // Populate free encrypted pages to exercise a larger multi-chunk file while
            // retaining precisely the existing portable fixture schema and records.
            database.execute_batch("CREATE TABLE scratch(value BLOB); INSERT INTO scratch VALUES (zeroblob(1048576)); DROP TABLE scratch;").unwrap();
            drop(database);
            let before = fs::read(&path).unwrap();
            let body = payload(&path, &key).unwrap();
            assert!(body.len() > 1024 * 1024);
            let archive = encrypt(&age, &public, &body).unwrap();
            assert!(!contains(&archive, key.as_slice()));
            let fault = fault_helper(directory.path(), &age);
            let timeout = Duration::from_secs(1);
            for (mode, error) in [
                ("stall", "helper timeout or wait failed"),
                ("inherit", "helper I/O deadline exceeded"),
            ] {
                let started = Instant::now();
                assert_eq!(
                    run_with_timeout(&fault, &[OsStr::new(mode)], &[], 64, timeout).err(),
                    Some(error)
                );
                assert!(
                    started.elapsed() < Duration::from_secs(3),
                    "synthetic helper exceeded caller deadline"
                );
            }
            // Control the exact failure: the self-built helper forwards to real age,
            // emits the complete authentic payload, and only then exits nonzero.
            let mut ciphertext = tempfile::NamedTempFile::new_in(staging.path()).unwrap();
            ciphertext.write_all(&archive).unwrap();
            ciphertext.flush().unwrap();
            let mut child = Command::new(&fault)
                .args([
                    OsStr::new("-d"),
                    OsStr::new("-i"),
                    OsStr::new("-"),
                    ciphertext.path().as_os_str(),
                ])
                .env_clear()
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(&identity).unwrap();
            let output = child.wait_with_output().unwrap();
            assert_eq!(output.status.code(), Some(23));
            let failed_body = Zeroizing::new(output.stdout);
            assert!(failed_body.as_slice() == body.as_slice());
            drop(ciphertext);
            assert_eq!(
                restore(&fault, &identity, &archive, staging.path()),
                Err("helper failed")
            );
            assert_eq!(fs::read_dir(staging.path()).unwrap().count(), 0);
            restore(&age, &identity, &archive, staging.path()).unwrap();
            assert_eq!(fs::read_dir(staging.path()).unwrap().count(), 0);
            let wrong = generate(&keygen).unwrap();
            let mut tampered = archive.to_vec();
            let last = tampered.len() - 1;
            tampered[last] ^= 1;
            let mut trailing = archive.to_vec();
            trailing.push(0);
            for (recovery, bytes) in [
                (wrong.as_slice(), archive.as_slice()),
                (&identity, &tampered),
                (&identity, &archive[..last]),
                (&identity, &trailing),
                (&identity, b"not age".as_slice()),
            ] {
                assert!(restore(&age, recovery, bytes, staging.path()).is_err());
                assert_eq!(fs::read_dir(staging.path()).unwrap().count(), 0);
            }
            let mut invalid = Zeroizing::new(body.to_vec());
            invalid.push(0);
            let invalid = encrypt(&age, &public, &invalid).unwrap();
            assert!(restore(&age, &identity, &invalid, staging.path()).is_err());
            let mut wrong_database_key = Zeroizing::new(body.to_vec());
            wrong_database_key[16] ^= 1;
            let wrong_database_key = encrypt(&age, &public, &wrong_database_key).unwrap();
            assert_eq!(
                restore(&age, &identity, &wrong_database_key, staging.path()),
                Err("database authentication failed")
            );
            assert!(restore(&age, b"AGE-PLUGIN-EXAMPLE", &archive, staging.path()).is_err());
            assert!(restore(
                &age,
                &identity,
                &vec![0; MAX_ARCHIVE as usize + 1],
                staging.path()
            )
            .is_err());
            assert!(restore(
                &directory.path().join("missing-helper"),
                &identity,
                &archive,
                staging.path()
            )
            .is_err());
            assert!(run(&age, &[OsStr::new("--version")], &[], 1).is_err());
            assert_eq!(fs::read_dir(staging.path()).unwrap().count(), 0);
            // Direct interoperability in both directions for legacy X25519 only.
            let classic = Identity::generate();
            let classic_key = classic.to_string();
            let classic_public =
                recipient(&keygen, classic_key.expose_secret().as_bytes()).unwrap();
            let old_archive = encode(&path, &key, &classic, FORMAT).unwrap();
            restore(
                &age,
                classic_key.expose_secret().as_bytes(),
                &old_archive,
                staging.path(),
            )
            .unwrap();
            let classic_archive = encrypt(&age, &classic_public, &body).unwrap();
            super::restore(&classic_archive, &classic).unwrap();
            // The pinned Rust X25519 tracer cannot decrypt a native PQ recipient.
            assert!(super::restore(&archive, &classic).is_err());
            assert_eq!(fs::read_dir(staging.path()).unwrap().count(), 0);
            assert!(before == fs::read(&path).unwrap());
            println!("Official age v1.4.0 PQ and legacy compatibility: {} payload bytes, {} ciphertext bytes", body.len(), archive.len());

            // Explicitly public synthetic CI fixture only, never a customer recovery key.
            if let Some(path) = std::env::var_os("DUKKANA_PQ_EXPORT_DIR") {
                let path = Path::new(&path);
                fs::create_dir_all(path).unwrap();
                for (name, bytes) in [
                    ("synthetic-pq.age", archive.as_slice()),
                    ("synthetic-pq.identity", identity.as_slice()),
                ] {
                    fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(path.join(name))
                        .unwrap()
                        .write_all(bytes)
                        .unwrap();
                }
            }
            if let Some(path) = std::env::var_os("DUKKANA_PQ_IMPORT_DIR") {
                let path = Path::new(&path);
                let imported_identity = read_bounded(
                    &path.join("synthetic-pq.identity"),
                    MAX_IDENTITY,
                    "recovery identity too large",
                )
                .unwrap();
                assert!(imported_identity.starts_with(b"AGE-SECRET-KEY-PQ-1"));
                let imported_archive = read_bounded(
                    &path.join("synthetic-pq.age"),
                    MAX_ARCHIVE,
                    "backup too large",
                )
                .unwrap();
                restore(&age, &imported_identity, &imported_archive, staging.path()).unwrap();
                assert_eq!(fs::read_dir(staging.path()).unwrap().count(), 0);
                println!("Imported synthetic PQ fixture and reprotected its key");
            }
            println!("Official age candidate passed");
        }
    }

    #[test]
    #[ignore = "requires explicitly provisioned and verified official age v1.4.0 binaries"]
    fn official_age_candidate() {
        official::exercise();
    }

    fn import_fixture(path: &Path) -> Result<()> {
        let recovery = read_bounded(
            &path.join("synthetic.identity"),
            MAX_IDENTITY,
            "recovery identity too large",
        )?;
        let identity: Identity = std::str::from_utf8(&recovery)
            .map_err(|_| "recovery identity invalid")?
            .parse()
            .map_err(|_| "recovery identity invalid")?;
        let bytes = read_bounded(&path.join("synthetic.age"), MAX_ARCHIVE, "backup too large")?;
        restore(&bytes, &identity)
    }

    pub fn round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("source.db");
        let working = directory.path().join("working.db");
        let mut key = Zeroizing::new([0; 32]);
        let mut working_key = Zeroizing::new([0; 32]);
        getrandom::fill(key.as_mut()).unwrap();
        getrandom::fill(working_key.as_mut()).unwrap();
        let identity = Identity::generate();
        let mut database = create_database(&source, &key).unwrap();
        migrate(&mut database, 1).unwrap();
        database
            .execute(
                "INSERT INTO fixture(value) VALUES ('portable-synthetic-record' || hex(zeroblob(40000)))",
                [],
            )
            .unwrap();
        let mut active = create_database(&working, &working_key).unwrap();
        migrate(&mut active, 1).unwrap();
        active
            .execute("INSERT INTO fixture(value) VALUES ('working-record')", [])
            .unwrap();
        drop(active);
        let before = fs::read(&working).unwrap();
        let snapshot_path = directory.path().join("snapshot.db");
        snapshot(
            &database,
            &snapshot_path,
            &key,
            SnapshotMethod::Export,
            || {},
        )
        .unwrap();
        let encrypted = encode(&snapshot_path, &key, &identity, FORMAT).unwrap();
        assert!(
            encrypted.len() > 64 * 1024,
            "fixture must span multiple age chunks"
        );
        assert!(!contains(&encrypted, key.as_slice()));
        assert!(!contains(&encrypted, b"portable-synthetic-record"));
        restore(&encrypted, &identity).unwrap();
        assert_eq!(
            restore(&encrypted, &Identity::generate()),
            Err("recovery rejected")
        );
        let mut tampered = encrypted.clone();
        let end = tampered.len() - 1;
        tampered[end] ^= 1;
        assert_eq!(restore(&tampered, &identity), Err("age payload invalid"));
        assert_eq!(
            restore(&encrypted[..end], &identity),
            Err("age payload invalid")
        );
        assert_eq!(
            restore(b"not an age file", &identity),
            Err("age format rejected")
        );
        assert_eq!(
            restore(
                &encode(&snapshot_path, &key, &identity, b"DUKTEST2").unwrap(),
                &identity
            ),
            Err("payload version or length unsupported")
        );
        assert_eq!(
            restore(
                &encode(&snapshot_path, &working_key, &identity, FORMAT).unwrap(),
                &identity
            ),
            Err("database authentication failed")
        );
        let damaged = directory.path().join("damaged.db");
        let mut damaged_bytes = fs::read(&snapshot_path).unwrap();
        let last = damaged_bytes.len() - 1;
        damaged_bytes[last] ^= 1;
        fs::write(&damaged, &damaged_bytes).unwrap();
        assert_eq!(
            restore(
                &encode(&damaged, &key, &identity, FORMAT).unwrap(),
                &identity
            ),
            Err("database is inconsistent")
        );
        let mut valid_schema = open_database(&snapshot_path, Ok(&key)).unwrap();
        migrate(&mut valid_schema, 2).unwrap();
        // A legitimate v2 fixture with a different row ID or unexpected child is also incompatible.
        valid_schema
            .execute("UPDATE fixture SET id = 2", [])
            .unwrap();
        assert_eq!(
            restore(
                &encode(&snapshot_path, &key, &identity, FORMAT).unwrap(),
                &identity
            ),
            Err("fixture mismatch")
        );
        valid_schema
            .execute("UPDATE fixture SET id = 1", [])
            .unwrap();
        valid_schema
            .execute("INSERT INTO fixture_child VALUES (1, 1)", [])
            .unwrap();
        assert_eq!(
            restore(
                &encode(&snapshot_path, &key, &identity, FORMAT).unwrap(),
                &identity
            ),
            Err("fixture mismatch")
        );
        valid_schema
            .pragma_update(None, "foreign_keys", false)
            .unwrap();
        valid_schema
            .execute("UPDATE fixture_child SET parent = 999", [])
            .unwrap();
        drop(valid_schema);
        assert_eq!(
            restore(
                &encode(&snapshot_path, &key, &identity, FORMAT).unwrap(),
                &identity
            ),
            Err("restored foreign keys invalid")
        );
        // Authenticated, readable SQLCipher is not enough: the actual schema is part of the restore contract.
        database.execute_batch("CREATE TABLE fixture_child(id TEXT PRIMARY KEY, parent TEXT NOT NULL); PRAGMA user_version = 2;").unwrap();
        let invalid_schema = directory.path().join("invalid-schema.db");
        snapshot(
            &database,
            &invalid_schema,
            &key,
            SnapshotMethod::Export,
            || {},
        )
        .unwrap();
        assert_eq!(
            restore(
                &encode(&invalid_schema, &key, &identity, FORMAT).unwrap(),
                &identity
            ),
            Err("restored schema mismatch")
        );
        database.pragma_update(None, "user_version", 1).unwrap();
        let migration_conflict = directory.path().join("migration-conflict.db");
        snapshot(
            &database,
            &migration_conflict,
            &key,
            SnapshotMethod::Export,
            || {},
        )
        .unwrap();
        assert_eq!(
            restore(
                &encode(&migration_conflict, &key, &identity, FORMAT).unwrap(),
                &identity
            ),
            Err("migration failed")
        );
        database.pragma_update(None, "user_version", 99).unwrap();
        drop(database);
        assert_eq!(
            restore(
                &encode(&source, &key, &identity, FORMAT).unwrap(),
                &identity
            ),
            Err("schema newer than supported")
        );
        println!("age portable fixture: {} bytes; native key-store reprotection and restored migration passed", encrypted.len());

        // Exercise the same filesystem import seam used by CI, including over-limit and truncated inputs.
        let exchange = tempfile::tempdir().unwrap();
        let identity_path = exchange.path().join("synthetic.identity");
        let archive_path = exchange.path().join("synthetic.age");
        fs::write(&identity_path, identity.to_string().expose_secret()).unwrap();
        fs::write(&archive_path, &encrypted).unwrap();
        import_fixture(exchange.path()).unwrap();
        fs::write(&archive_path, &encrypted[..encrypted.len() - 1]).unwrap();
        assert_eq!(import_fixture(exchange.path()), Err("age payload invalid"));
        fs::File::create(&archive_path)
            .unwrap()
            .set_len(MAX_ARCHIVE + 1)
            .unwrap();
        assert_eq!(import_fixture(exchange.path()), Err("backup too large"));
        fs::File::create(&identity_path)
            .unwrap()
            .set_len(MAX_IDENTITY + 1)
            .unwrap();
        assert_eq!(
            import_fixture(exchange.path()),
            Err("recovery identity too large")
        );

        // Explicit opt-in for synthetic CI exchange only. The identity is a public
        // test fixture, never an application recovery key. Do not upload real data.
        if let Some(path) = std::env::var_os("DUKKANA_PORTABLE_EXPORT_DIR") {
            let path = Path::new(&path);
            fs::create_dir_all(path).unwrap();
            fs::write(path.join("synthetic.age"), &encrypted).unwrap();
            fs::write(
                path.join("synthetic.identity"),
                identity.to_string().expose_secret(),
            )
            .unwrap();
        }
        if let Some(path) = std::env::var_os("DUKKANA_PORTABLE_IMPORT_DIR") {
            let path = Path::new(&path);
            import_fixture(path).unwrap();
            println!("Imported synthetic portable fixture and reprotected its key");
        }
        assert_eq!(before, fs::read(&working).unwrap());
        let active = open_database(&working, Ok(&working_key)).unwrap();
        assert_eq!(
            active
                .query_row("SELECT value FROM fixture", [], |row| row
                    .get::<_, String>(0))
                .unwrap(),
            "working-record"
        );
    }
}
