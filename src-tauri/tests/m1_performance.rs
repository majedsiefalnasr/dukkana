//! Synthetic SQLCipher workload; no production schema, keys or customer data.
use rusqlite::{params, Connection, ErrorCode};
use std::{
    collections::BTreeMap,
    path::Path,
    process::Command,
    sync::Barrier,
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

const EXPECTED_PRODUCTS: i64 = 10_000;
const EXPECTED_CUSTOMERS: i64 = 25_000;
const EXPECTED_SALES: i64 = 250_000;
const EXPECTED_PRODUCT_PRICE_SUM: i64 = 4_995_000;
const EXPECTED_SALES_AMOUNT_SUM: i64 = 124_875_000;
const EXPECTED_SALES_PER_PRODUCT: i64 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpKind {
    PointRead,
    AggregateRead,
    TxWrite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ErrorKind {
    BusyOrLocked,
    ConstraintOrIntegrity,
    ValueMismatch,
    SqlOther,
}

struct OpRecord {
    id: u64,
    client_id: i64,
    kind: OpKind,
    started_at: Duration,
    finished_at: Duration,
    scheduled_latency: Duration,
    exec_latency: Duration,
    error: Option<ErrorKind>,
}

fn connect(path: &Path, key: &[u8; 32]) -> Connection {
    let db = Connection::open(path).unwrap();
    db.key(None::<&str>, key, false).unwrap();
    db.busy_timeout(Duration::from_secs(10)).unwrap();
    db.pragma_update(None, "foreign_keys", true).unwrap();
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

fn verify_seeded_aggregates(db: &Connection, label: &str) {
    assert_eq!(
        count(db, "synthetic_products"),
        EXPECTED_PRODUCTS,
        "{label}: product count mismatch"
    );
    assert_eq!(
        count(db, "synthetic_customers"),
        EXPECTED_CUSTOMERS,
        "{label}: customer count mismatch"
    );
    let product_sum: i64 = db
        .query_row("SELECT sum(price) FROM synthetic_products", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(
        product_sum, EXPECTED_PRODUCT_PRICE_SUM,
        "{label}: product price sum mismatch"
    );
    let (sales_count, sales_sum): (i64, i64) = db
        .query_row(
            "SELECT count(*), sum(amount) FROM synthetic_sales",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(sales_count, EXPECTED_SALES, "{label}: sales count mismatch");
    assert_eq!(
        sales_sum, EXPECTED_SALES_AMOUNT_SUM,
        "{label}: sales amount sum mismatch"
    );
}

fn expected_value(id: i64) -> i64 {
    id * 3 + 7
}

fn expected_checksum(value: i64, client_id: i64) -> i64 {
    value ^ (client_id * 131 + 17)
}

fn read_paired_operations(db: &Connection, label: &str) -> BTreeMap<i64, (i64, i64)> {
    let op_count = count(db, "synthetic_operations");
    let journal_count = count(db, "synthetic_operation_journal");
    assert_eq!(
        op_count, journal_count,
        "{label}: paired operation/journal count mismatch"
    );

    let mut stmt = db
        .prepare(
            "SELECT o.id, o.client_id, o.value, j.op_id, j.client_id, j.checksum
             FROM synthetic_operations o
             LEFT JOIN synthetic_operation_journal j ON j.op_id = o.id
             ORDER BY o.id",
        )
        .unwrap();
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Option<i64>>(3)?,
                row.get::<_, Option<i64>>(4)?,
                row.get::<_, Option<i64>>(5)?,
            ))
        })
        .unwrap();
    let mut map = BTreeMap::new();
    for row in rows {
        let (id, client_id, value, j_id, j_client, j_checksum) = row.unwrap();
        assert_eq!(j_id, Some(id), "{label}: missing journal row for op {id}");
        assert_eq!(
            j_client,
            Some(client_id),
            "{label}: client mismatch for op {id}"
        );
        assert_eq!(
            j_checksum,
            Some(expected_checksum(value, client_id)),
            "{label}: checksum mismatch for op {id}"
        );
        map.insert(id, (client_id, value));
    }
    let orphans: i64 = db
        .query_row(
            "SELECT count(*) FROM synthetic_operation_journal j
             LEFT JOIN synthetic_operations o ON o.id = j.op_id
             WHERE o.id IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(orphans, 0, "{label}: orphan journal rows found");
    map
}

fn classify_sql_error(err: &rusqlite::Error) -> ErrorKind {
    match err {
        rusqlite::Error::SqliteFailure(ffi, _) => match ffi.code {
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => ErrorKind::BusyOrLocked,
            ErrorCode::ConstraintViolation | ErrorCode::DatabaseCorrupt => {
                ErrorKind::ConstraintOrIntegrity
            }
            _ => ErrorKind::SqlOther,
        },
        _ => ErrorKind::SqlOther,
    }
}

fn percentile(sorted: &[Duration], p: usize) -> Duration {
    sorted[(sorted.len() * p).div_ceil(100) - 1]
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
    db.execute_batch(
        "BEGIN;
        CREATE TABLE synthetic_products(id INTEGER PRIMARY KEY, price INTEGER NOT NULL);
        CREATE TABLE synthetic_customers(id INTEGER PRIMARY KEY, name TEXT NOT NULL);
        CREATE TABLE synthetic_sales(id INTEGER PRIMARY KEY, product_id INTEGER NOT NULL, customer_id INTEGER NOT NULL, amount INTEGER NOT NULL);
        CREATE TABLE synthetic_operations(id INTEGER PRIMARY KEY, client_id INTEGER NOT NULL, value INTEGER NOT NULL);
        CREATE TABLE synthetic_operation_journal(
            op_id INTEGER PRIMARY KEY,
            client_id INTEGER NOT NULL,
            checksum INTEGER NOT NULL,
            FOREIGN KEY(op_id) REFERENCES synthetic_operations(id)
        );
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<10000)
            INSERT INTO synthetic_products SELECT i, i%1000 FROM n;
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<25000)
            INSERT INTO synthetic_customers SELECT i, 'Synthetic customer '||i FROM n;
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<250000)
            INSERT INTO synthetic_sales SELECT i, 1+i%10000, 1+i%25000, i%1000 FROM n;
        CREATE INDEX idx_synthetic_sales_product_id ON synthetic_sales(product_id);
        COMMIT;",
    )
    .unwrap();
    verify_seeded_aggregates(&db, "source-after-seed");
    println!(
        "seed rows=10000 products,25000 customers,250000 sales (indexed product_id); elapsed={:?}",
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
    let op_kind = |id: u64| match (id / clients as u64 + id % clients as u64) % 4 {
        0 => OpKind::PointRead,
        1 => OpKind::AggregateRead,
        _ => OpKind::TxWrite,
    };
    let connections: Vec<_> = (0..clients)
        .map(|_| {
            let connection = connect(&path, &key);
            assert_eq!(count(&connection, "synthetic_products"), EXPECTED_PRODUCTS);
            connection
        })
        .collect();
    let ready = Barrier::new(clients + 1);
    let start = std::sync::OnceLock::new();
    let (mut results, backup_start, backup_end) = thread::scope(|scope| {
        let workers: Vec<_> = connections
            .into_iter()
            .enumerate()
            .map(|(client, mut connection)| {
                let ready = &ready;
                let start = &start;
                scope.spawn(move || {
                    let client_id = i64::try_from(client).unwrap();
                    ready.wait();
                    let epoch: Instant = *start.wait();
                    let mut results = Vec::new();
                    for id in (client as u64..operations).step_by(clients) {
                        let scheduled_at = Duration::from_millis(id * 100);
                        let deadline = epoch + scheduled_at;
                        thread::sleep(deadline.saturating_duration_since(Instant::now()));
                        let started_at = epoch.elapsed();
                        let kind = op_kind(id);
                        let error = match kind {
                            OpKind::PointRead => {
                                let sale_id = i64::try_from(1 + id % 250_000).unwrap();
                                match connection.query_row(
                                    "SELECT amount FROM synthetic_sales WHERE id=?1",
                                    [sale_id],
                                    |row| row.get::<_, i64>(0),
                                ) {
                                    Ok(amount) if amount == sale_id % 1000 => None,
                                    Ok(_) => Some(ErrorKind::ValueMismatch),
                                    Err(err) => Some(classify_sql_error(&err)),
                                }
                            }
                            OpKind::AggregateRead => {
                                let product_id = i64::try_from(1 + id % 10_000).unwrap();
                                let expected_sum =
                                    EXPECTED_SALES_PER_PRODUCT * ((product_id - 1) % 1000);
                                match connection.query_row(
                                    "SELECT count(*), sum(amount) FROM synthetic_sales WHERE product_id=?1",
                                    [product_id],
                                    |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
                                ) {
                                    Ok((cnt, sum))
                                        if cnt == EXPECTED_SALES_PER_PRODUCT
                                            && sum == expected_sum =>
                                    {
                                        None
                                    }
                                    Ok(_) => Some(ErrorKind::ValueMismatch),
                                    Err(err) => Some(classify_sql_error(&err)),
                                }
                            }
                            OpKind::TxWrite => {
                                let op_id = i64::try_from(id).unwrap();
                                let value = expected_value(op_id);
                                let checksum = expected_checksum(value, client_id);
                                let tx_result = connection.transaction().and_then(|tx| {
                                    let r1 = tx.execute(
                                        "INSERT INTO synthetic_operations(id, client_id, value) VALUES (?1, ?2, ?3)",
                                        params![op_id, client_id, value],
                                    )?;
                                    let r2 = tx.execute(
                                        "INSERT INTO synthetic_operation_journal(op_id, client_id, checksum) VALUES (?1, ?2, ?3)",
                                        params![op_id, client_id, checksum],
                                    )?;
                                    tx.commit()?;
                                    Ok((r1, r2))
                                });
                                match tx_result {
                                    Ok((1, 1)) => None,
                                    Ok(_) => Some(ErrorKind::ValueMismatch),
                                    Err(err) => Some(classify_sql_error(&err)),
                                }
                            }
                        };
                        let finished_at = epoch.elapsed();
                        results.push(OpRecord {
                            id,
                            client_id,
                            kind,
                            started_at,
                            finished_at,
                            scheduled_latency: finished_at.saturating_sub(scheduled_at),
                            exec_latency: finished_at.saturating_sub(started_at),
                            error,
                        });
                    }
                    results
                })
            })
            .collect();
        ready.wait();
        let epoch = Instant::now();
        start.set(epoch).unwrap();
        let export_target_id = (operations / 2..operations)
            .find(|&id| op_kind(id) == OpKind::TxWrite)
            .expect("workload must include a write slot in the second half");
        // Align export just before a known TxWrite slot so the real export window overlaps a write.
        let export_delay =
            Duration::from_millis(export_target_id * 100).saturating_sub(Duration::from_millis(5));
        thread::sleep(export_delay);
        let backup_start = epoch.elapsed();
        db.execute(
            "ATTACH DATABASE ?1 AS snapshot KEY ?2",
            params![snapshot.to_str().unwrap(), snapshot_key.as_slice()],
        )
        .unwrap();
        db.query_row("SELECT sqlcipher_export('snapshot')", [], |_| Ok(()))
            .unwrap();
        db.execute_batch("DETACH DATABASE snapshot").unwrap();
        let backup_end = epoch.elapsed();
        let results = workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>();
        (results, backup_start, backup_end)
    });

    results.sort_by_key(|r| r.id);
    let duplicates = results.windows(2).filter(|p| p[0].id == p[1].id).count();
    let lost = (0..operations)
        .filter(|id| results.binary_search_by_key(id, |r| r.id).is_err())
        .count();

    let mut err_busy = 0usize;
    let mut err_constraint = 0usize;
    let mut err_mismatch = 0usize;
    let mut err_sql_other = 0usize;
    let mut point_reads = 0usize;
    let mut aggregate_reads = 0usize;
    let mut writes = 0usize;
    let mut overlap_reads = 0usize;
    let mut overlap_aggregates = 0usize;
    let mut overlap_writes = 0usize;

    for r in &results {
        match r.kind {
            OpKind::PointRead => point_reads += 1,
            OpKind::AggregateRead => aggregate_reads += 1,
            OpKind::TxWrite => writes += 1,
        }
        let overlaps = r.started_at < backup_end && r.finished_at > backup_start;
        if overlaps {
            match r.kind {
                OpKind::PointRead => overlap_reads += 1,
                OpKind::AggregateRead => overlap_aggregates += 1,
                OpKind::TxWrite => overlap_writes += 1,
            }
        }
        match r.error {
            None => {}
            Some(ErrorKind::BusyOrLocked) => err_busy += 1,
            Some(ErrorKind::ConstraintOrIntegrity) => err_constraint += 1,
            Some(ErrorKind::ValueMismatch) => err_mismatch += 1,
            Some(ErrorKind::SqlOther) => err_sql_other += 1,
        }
    }
    let total_errors = err_busy + err_constraint + err_mismatch + err_sql_other;
    let overlap_total = overlap_reads + overlap_aggregates + overlap_writes;

    let mut sched_lat: Vec<_> = results.iter().map(|r| r.scheduled_latency).collect();
    sched_lat.sort_unstable();
    let mut exec_lat: Vec<_> = results.iter().map(|r| r.exec_latency).collect();
    exec_lat.sort_unstable();
    let backup_duration = backup_end.saturating_sub(backup_start);
    let actual_elapsed = results
        .iter()
        .map(|r| r.finished_at)
        .max()
        .unwrap()
        .max(backup_end);
    let throughput = results.len() as f64 / actual_elapsed.as_secs_f64();

    let source_writes = read_paired_operations(&db, "source");
    let expected_writes: BTreeMap<i64, (i64, i64)> = results
        .iter()
        .filter(|r| r.kind == OpKind::TxWrite)
        .map(|r| {
            let id = i64::try_from(r.id).unwrap();
            (id, (r.client_id, expected_value(id)))
        })
        .collect();

    integrity(&db);
    let backup = connect(&snapshot, &snapshot_key);
    integrity(&backup);
    verify_seeded_aggregates(&backup, "snapshot");
    let snapshot_writes = read_paired_operations(&backup, "snapshot");

    let mut committed_before = 0usize;
    let mut started_after = 0usize;
    let mut overlapping_writes_checked = 0usize;
    for r in results.iter().filter(|r| r.kind == OpKind::TxWrite) {
        let id = i64::try_from(r.id).unwrap();
        let expected = (r.client_id, expected_value(id));
        if r.finished_at <= backup_start {
            committed_before += 1;
            assert_eq!(
                snapshot_writes.get(&id),
                Some(&expected),
                "write {id} committed before export window must exist in snapshot"
            );
        } else if r.started_at >= backup_end {
            started_after += 1;
            assert_eq!(
                snapshot_writes.get(&id),
                None,
                "write {id} started after export window must be excluded from snapshot"
            );
        } else {
            overlapping_writes_checked += 1;
            if let Some(actual) = snapshot_writes.get(&id) {
                assert_eq!(
                    actual, &expected,
                    "overlapping write {id} in snapshot has wrong value"
                );
            }
        }
    }

    assert_ne!(
        &std::fs::read(&snapshot).unwrap()[..16],
        b"SQLite format 3\0"
    );

    println!(
        "configured duration={seconds}s actual_elapsed={actual_elapsed:?} throughput={throughput:.2} ops/s clients={clients} operations={} point_reads={point_reads} aggregate_reads={aggregate_reads} tx_writes={writes}",
        results.len()
    );
    println!(
        "errors total={total_errors} busy_or_locked={err_busy} constraint_or_integrity={err_constraint} value_mismatch={err_mismatch} sql_other={err_sql_other} lost={lost} duplicates={duplicates}"
    );
    println!(
        "latency (scheduled start to completion): min={:?} p50={:?} p95={:?} p99={:?} max={:?}",
        sched_lat[0],
        percentile(&sched_lat, 50),
        percentile(&sched_lat, 95),
        percentile(&sched_lat, 99),
        sched_lat[sched_lat.len() - 1]
    );
    println!(
        "latency (execution duration): min={:?} p50={:?} p95={:?} p99={:?} max={:?}",
        exec_lat[0],
        percentile(&exec_lat, 50),
        percentile(&exec_lat, 95),
        percentile(&exec_lat, 99),
        exec_lat[exec_lat.len() - 1]
    );
    println!(
        "export window=[{backup_start:?}, {backup_end:?}] duration={backup_duration:?} bytes={} overlap_ops={overlap_total} (reads={overlap_reads} aggregates={overlap_aggregates} writes={overlap_writes})",
        std::fs::metadata(&snapshot).unwrap().len()
    );
    println!(
        "snapshot writes={} committed_before={committed_before} overlapping_writes={overlapping_writes_checked} started_after_excluded={started_after}",
        snapshot_writes.len()
    );
    println!("peak RSS: unavailable within portable harness; measure externally with platform process monitor");

    assert_eq!((total_errors, lost, duplicates), (0, 0, 0));
    assert_eq!(source_writes, expected_writes);
    assert!(
        overlap_total > 0,
        "export window did not overlap any concurrent operation"
    );
    assert!(
        overlap_writes > 0,
        "export window did not overlap any concurrent write operation"
    );
    assert!(
        committed_before > 0,
        "expected writes committed before export window"
    );
    assert!(
        started_after > 0,
        "expected writes started after export window"
    );
    assert!(
        percentile(&sched_lat, 95) <= Duration::from_millis(100),
        "p95 exceeds 100 ms"
    );
    assert!(
        percentile(&sched_lat, 99) <= Duration::from_millis(500),
        "p99 exceeds 500 ms"
    );
}
