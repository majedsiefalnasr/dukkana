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
    // SQLite reads a very short file as a new database, so require a whole first page.
    if fs::metadata(path)
        .map_err(|_| "database unavailable")?
        .len()
        < PAGE_SIZE
    {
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

    #[test]
    fn native_keychain_round_trip() {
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
