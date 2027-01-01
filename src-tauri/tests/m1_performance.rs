//! Synthetic SQLCipher workload; no production schema, keys or customer data.
use rusqlite::{params, Connection};
use std::{
    path::Path,
    process::Command,
    sync::Barrier,
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

fn connect(path: &Path, key: &[u8; 32]) -> Connection {
    let db = Connection::open(path).unwrap();
    db.key(None::<&str>, key, false).unwrap();
    db.busy_timeout(Duration::from_secs(10)).unwrap();
    db
}

fn count(db: &Connection, table: &str) -> i64 {
    db.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn integrity(db: &Connection) {
    let result: String = db
        .pragma_query_value(None, "integrity_check", |row| row.get(0))
        .unwrap();
    assert_eq!(result, "ok");
    let mut statement = db.prepare("PRAGMA cipher_integrity_check").unwrap();
    assert!(
        !statement.exists([]).unwrap(),
        "Cipher integrity check returned errors"
    );
}

fn command_output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_else(|| "unavailable".into())
}

#[test]
#[ignore = "M1 performance soak benchmark"]
fn m1_performance_soak() {
    let seconds: u64 = std::env::var("DUKKANA_PERF_DURATION_SECS")
        .unwrap_or_else(|_| "1800".into())
        .parse()
        .unwrap();
    assert!(seconds >= 2);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("synthetic.db");
    let snapshot = directory.path().join("snapshot.db");
    let mut key = Zeroizing::new([0; 32]);
    let mut snapshot_key = Zeroizing::new([0; 32]);
    getrandom::fill(key.as_mut()).unwrap();
    getrandom::fill(snapshot_key.as_mut()).unwrap();
    let db = connect(&path, &key);
    let journal: String = db
        .query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))
        .unwrap();
    assert_eq!(journal, "wal");
    let seed_start = Instant::now();
    db.execute_batch("BEGIN;
        CREATE TABLE synthetic_products(id INTEGER PRIMARY KEY, price INTEGER NOT NULL);
        CREATE TABLE synthetic_customers(id INTEGER PRIMARY KEY, name TEXT NOT NULL);
        CREATE TABLE synthetic_sales(id INTEGER PRIMARY KEY, product_id INTEGER NOT NULL, customer_id INTEGER NOT NULL, amount INTEGER NOT NULL);
        CREATE TABLE synthetic_operations(id INTEGER PRIMARY KEY, value INTEGER NOT NULL);
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<10000)
            INSERT INTO synthetic_products SELECT i, i%1000 FROM n;
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<25000)
            INSERT INTO synthetic_customers SELECT i, 'Synthetic customer '||i FROM n;
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<250000)
            INSERT INTO synthetic_sales SELECT i, 1+i%10000, 1+i%25000, i%1000 FROM n;
        COMMIT;").unwrap();
    assert_eq!(count(&db, "synthetic_products"), 10_000);
    assert_eq!(count(&db, "synthetic_customers"), 25_000);
    assert_eq!(count(&db, "synthetic_sales"), 250_000);
    println!(
        "seed rows=10000 products,25000 customers,250000 sales; elapsed={:?}",
        seed_start.elapsed()
    );
    for pragma in [
        "cipher_version",
        "cipher_provider",
        "cipher_provider_version",
    ] {
        let value: String = db
            .pragma_query_value(None, pragma, |row| row.get(0))
            .unwrap();
        println!("{pragma}={value}");
    }
    println!(
        "SQLite={} Rust={} OS={} arch={} logical CPUs={:?}",
        rusqlite::version(),
        command_output("rustc", &["--version"]),
        std::env::consts::OS,
        std::env::consts::ARCH,
        thread::available_parallelism()
    );
    if cfg!(target_os = "macos") {
        println!(
            "hardware={} RAM bytes={}",
            command_output("sysctl", &["-n", "machdep.cpu.brand_string"]),
            command_output("sysctl", &["-n", "hw.memsize"])
        );
    }
    let clients = 8;
    let operations = seconds * 10;
    let is_write = |id: u64| (id / 8 + id % 8) % 2 == 1;
    let connections: Vec<_> = (0..clients)
        .map(|_| {
            let connection = connect(&path, &key);
            assert_eq!(count(&connection, "synthetic_products"), 10_000);
            connection
        })
        .collect();
    let ready = Barrier::new(clients + 1);
    let start = std::sync::OnceLock::new();
    let (mut results, backup_duration) = thread::scope(|scope| {
        let workers: Vec<_> = connections
            .into_iter()
            .enumerate()
            .map(|(client, connection)| {
                let ready = &ready;
                let start = &start;
                scope.spawn(move || {
                    ready.wait();
                    let epoch: Instant = *start.wait();
                    let mut results = Vec::new();
                    for id in (client as u64..operations).step_by(clients) {
                        let deadline = epoch + Duration::from_millis(id * 100);
                        thread::sleep(deadline.saturating_duration_since(Instant::now()));
                        // Read historical data and check its contents, or insert a unique write ID.
                        let result = if !is_write(id) {
                            let sale_id = i64::try_from(1 + id % 250_000).unwrap();
                            connection
                                .query_row(
                                    "SELECT amount FROM synthetic_sales WHERE id=?1",
                                    [sale_id],
                                    |row| row.get::<_, i64>(0),
                                )
                                .map(|amount| amount == sale_id % 1000)
                        } else {
                            connection
                                .execute(
                                    "INSERT INTO synthetic_operations VALUES (?1,?1)",
                                    [i64::try_from(id).unwrap()],
                                )
                                .map(|rows| rows == 1)
                        };
                        results.push((id, deadline.elapsed(), matches!(result, Ok(true))));
                    }
                    results
                })
            })
            .collect();
        ready.wait();
        let epoch = Instant::now();
        start.set(epoch).unwrap();
        thread::sleep(Duration::from_millis(seconds * 500));
        let backup_start = Instant::now();
        db.execute(
            "ATTACH DATABASE ?1 AS snapshot KEY ?2",
            params![snapshot.to_str().unwrap(), snapshot_key.as_slice()],
        )
        .unwrap();
        db.query_row("SELECT sqlcipher_export('snapshot')", [], |_| Ok(()))
            .unwrap();
        db.execute_batch("DETACH DATABASE snapshot").unwrap();
        let backup_duration = backup_start.elapsed();
        let results = workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>();
        (results, backup_duration)
    });
    results.sort_by_key(|result| result.0);
    let errors = results.iter().filter(|result| !result.2).count();
    let duplicates = results
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .count();
    let lost = (0..operations)
        .filter(|id| results.binary_search_by_key(id, |result| result.0).is_err())
        .count();
    let mut latency: Vec<_> = results.iter().map(|result| result.1).collect();
    latency.sort_unstable();
    let percentile = |p: usize| latency[(latency.len() * p).div_ceil(100) - 1];
    let write_count = count(&db, "synthetic_operations");
    let mut statement = db
        .prepare("SELECT id,value FROM synthetic_operations ORDER BY id")
        .unwrap();
    let writes = statement
        .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    let expected_writes: Vec<_> = (0..operations)
        .filter(|&id| is_write(id))
        .map(|id| {
            let id = i64::try_from(id).unwrap();
            (id, id)
        })
        .collect();
    println!("configured duration={seconds}s clients={clients} operations={} writes={write_count} errors={errors} lost={lost} duplicates={duplicates}", results.len());
    println!(
        "latency (scheduled start to completion): min={:?} p50={:?} p95={:?} p99={:?} max={:?}",
        latency[0],
        percentile(50),
        percentile(95),
        percentile(99),
        latency[latency.len() - 1]
    );
    println!(
        "encrypted export duration={backup_duration:?} bytes={}",
        std::fs::metadata(&snapshot).unwrap().len()
    );
    assert_eq!((errors, lost, duplicates), (0, 0, 0));
    assert_eq!(writes, expected_writes);
    assert!(
        percentile(95) <= Duration::from_millis(100),
        "p95 exceeds 100 ms"
    );
    assert!(
        percentile(99) <= Duration::from_millis(500),
        "p99 exceeds 500 ms"
    );
    integrity(&db);
    let backup = connect(&snapshot, &snapshot_key);
    integrity(&backup);
    assert_eq!(count(&backup, "synthetic_products"), 10_000);
    assert_eq!(count(&backup, "synthetic_customers"), 25_000);
    assert_eq!(count(&backup, "synthetic_sales"), 250_000);
    assert!(count(&backup, "synthetic_operations") > 0);
    assert_ne!(
        &std::fs::read(&snapshot).unwrap()[..16],
        b"SQLite format 3\0"
    );
    println!("peak RSS: unavailable within portable harness; measure externally with platform process monitor");
}
