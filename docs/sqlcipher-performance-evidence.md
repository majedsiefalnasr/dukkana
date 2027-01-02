# SQLCipher Performance Evidence

Durable synthetic benchmark and concurrency evidence retained from M1 engineering acceptance (issue [#40](https://github.com/majedsiefalnasr/dukkana/issues/40), merged in PR [#56](https://github.com/majedsiefalnasr/dukkana/pull/56)). For desktop startup, memory and motion measurements, see [measurement-contract.md](measurement-contract.md) and [desktop-performance-baseline.md](desktop-performance-baseline.md).

## Method

`src-tauri/tests/m1_performance.rs` creates a disposable, independently keyed SQLCipher database and an encrypted export using a separate random key. Synthetic tables are private to the test, with 10,000 products, 25,000 customers and 250,000 historical sales (with an index on `synthetic_sales(product_id)`), plus paired `synthetic_operations` and `synthetic_operation_journal` tables (foreign-key linked with `PRAGMA foreign_keys = ON`).

Eight independent authenticated WAL connections each rotate across point reads of historical sales, indexed deterministic per-product aggregate reads (`count(*)` and `sum(amount)`), and multirow transactional paired writes (atomic inserts into both tables with matching `client_id` and deterministic checksum). Across the clients the test schedules 10 operations per second, records each operation's `started_at`/`finished_at` window and error classification (`busy_or_locked`, `constraint_or_integrity`, `value_mismatch`, `sql_other`), and schedules an encrypted `sqlcipher_export` 5 ms before the first `TxWrite` slot at or after the midpoint (without altering the nominal rate or slowing DB operations) with its own `[backup_start, backup_end]` window.

It asserts real overlap between concurrent operations **and at least one write** (`overlap_total > 0` and `overlap_writes > 0`), source and snapshot integrity and exact seeded aggregates, paired row/checksum invariants with zero orphans, the complete source write ledger, every write committed before `backup_start` present in the snapshot, and every write started after `backup_end` excluded from the snapshot. Latency is reported both from scheduled start to completion (nearest-rank SLA gate: p95 <= 100 ms, p99 <= 500 ms) and as execution duration, alongside actual elapsed time and throughput.

## Reproducing

Run the explicit ignored test on available hardware:

```sh
DUKKANA_PERF_DURATION_SECS=1800 /usr/bin/time -l cargo test --manifest-path src-tauri/Cargo.toml --locked --test m1_performance -- --ignored --nocapture
```

## Available Hardware Soak (Apple M3 Pro)

The first 30-minute attempt was interrupted by session teardown (exit 144) and its raw output was retained. The completed rerun exited 0 with the debug profile on Apple M3 Pro, 11 logical CPUs, 18 GiB RAM, macOS ARM64, Rust 1.101.0, SQLCipher Community 4.20.0, SQLite 3.54.1 and OpenSSL 4.1.1. It exercised the full 10,000 / 25,000 / 250,000 synthetic dataset:

| Measurement                                         |                                                                                                                 Completed 30-minute soak |
| --------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------: |
| Seed duration                                       |                                                                                                                            423.886416 ms |
| Configured duration / actual elapsed / throughput   |                                                                                                1,800 s / 1,799.904302417 s / 10.00 ops/s |
| Workload mix                                        |                                                                   4,500 point reads / 4,500 aggregate reads / 9,000 transactional writes |
| Lost / duplicate / errors                           |                                                                                                          0 / 0 / 0 (all error classes 0) |
| Scheduled-to-completion min / p50 / p95 / p99 / max |                                                                   183.208 µs / 5.291958 ms / 11.063875 ms / 11.899375 ms / 300.862333 ms |
| Execution duration min / p50 / p95 / p99 / max      |                                                                        48.834 µs / 1.058041 ms / 1.9825 ms / 2.808458 ms / 295.785291 ms |
| Encrypted export window / duration                  |                                                                                          [900.100324 s, 900.281379083 s] / 181.055083 ms |
| Export size                                         |                                                                                                                          8,163,328 bytes |
| Export overlap                                      |                                                                                                                                 2 writes |
| Snapshot write invariants                           | 4,501 total; 4,500 committed before export retained; 2 overlapping; 4,498 started after export excluded (one overlapping write included) |
| Test result / elapsed wall time                     |                                                                                   1 passed / 1,801.80 s; `/usr/bin/time` real 1,803.21 s |
| Maximum resident set size                           |                                                                      133,791,744 bytes (Cargo command plus subprocess; not isolated app) |
| Peak memory footprint                               |                                                                                                                         82,690,696 bytes |

## Limits and Open Gates

- All assertions passed, including source and snapshot integrity, exact seeded aggregates, paired row/checksum invariants, zero orphans, the complete write ledger, export-window inclusion/exclusion rules, and the scheduled latency thresholds (p95 <= 100 ms, p99 <= 500 ms).
- This synthetic workload provides no physical reference-device (Core i3 x64 / 4–8 GB) or saturation evidence, and does not establish whole-product response latency or portable `.age` backup timing.
- The application's `database_operation` (`src-tauri/src/main.rs`) holds the single database mutex for a whole backup or restore, so Backups cannot yet overlap routine data work as specified in [issue #29](https://github.com/majedsiefalnasr/dukkana/issues/29). Tracked in [issue #53](https://github.com/majedsiefalnasr/dukkana/issues/53) (required before M3).
