# Database comparison — experimental results

Date: 2026-12-31. Base: `origin/develop` at `80ae4f3`. Throwaway worktree; no production code or dependency changes.

## Environment and evidence

Docker Linux/ARM64 on macOS ARM64, 2 CPU and 2 GiB container limits, local container filesystem, no network, separate disposable container per engine. Image ID `sha256:6a200c56bac05fb777ced28ecf9cfdb010c79243551cdf8c61a252b99f909a08`. Python standard SQLite 3.46.1 (Debian package 3.46.1-7+deb13u2), SQLCipher 4.22.0 community (SQLite 3.55.0, sqlcipher3 0.7.0), PostgreSQL 17.12 (Debian, psycopg2 2.9.10). The initial pysqlcipher3 1.2.0 wheel build failed; the replacement built and verified `PRAGMA cipher_version`. Raw evidence and reproduction scripts are currently local to the separate `prototype/database-comparison` worktree under `prototypes/database-comparison/`: `sqlite.json`, `sqlcipher.json`, `postgres.json` and matching `-large.json` files, `benchmark.py`, `Dockerfile`, `run.sh`, and `README.md`. They have not been committed or published.

All six runs exited zero. Independent count verification: each small result reports 7,800 mixed operations, 2,601 committed sales and 52,601 restored sales; each large result reports 39,000 mixed operations, 13,005 committed sales and 263,005 restored sales. All six have zero operation errors, matching sale/item/audit counts, total and stock aggregate; SQLite variants pass integrity and foreign-key checks. SQLCipher rejected the wrong key and the backup had no plaintext SQLite header. These checks do not prove per-row equality or all business correctness.

## Throughput

Median of three repetitions at each client count. An operation is a four-statement transactional sale or a pair of indexed reads, not a single sale. No think time; this is saturation, not human shop traffic.

| Initial historical sales | Concurrent workers | SQLite ops/s | SQLCipher ops/s | PostgreSQL ops/s |
| -----------------------: | -----------------: | -----------: | --------------: | ---------------: |
|                   50,000 |                  1 |      1,959.9 |         1,607.9 |          5,981.9 |
|                   50,000 |                  4 |      3,533.3 |         1,694.5 |         14,871.3 |
|                   50,000 |                  8 |      2,547.9 |           957.0 |         22,193.7 |
|                  250,000 |                  1 |      4,172.4 |         2,503.5 |          5,525.0 |
|                  250,000 |                  4 |      4,613.6 |         1,748.4 |         13,968.6 |
|                  250,000 |                  8 |      4,677.4 |         1,405.0 |         20,636.6 |

## Latency at 8 workers

Median of per-repetition percentiles, in milliseconds, not pooled percentiles.

| Scenario | Metric        |  SQLite | SQLCipher | PostgreSQL |
| -------- | ------------- | ------: | --------: | ---------: |
| 50k      | Write p95     |   2.068 |     3.936 |      1.067 |
| 50k      | Write p99     | 130.587 |   334.313 |      1.205 |
| 50k      | Read-pair p95 |   0.019 |     0.333 |      0.246 |
| 250k     | Write p95     |   1.078 |     6.427 |      1.242 |
| 250k     | Write p99     |   5.042 |   131.634 |      1.741 |
| 250k     | Read-pair p95 |   0.034 |     0.447 |      0.300 |

Eight-worker large throughput ranges: SQLite 4,491.7–4,939.0; SQLCipher 1,221.3–1,726.3; PostgreSQL 20,140.7–21,562.6. Small ranges: 898.9–2,695.6; 870.1–1,107.2; 21,970.2–22,359.3 respectively. Tail latency under contention matters; SQLite and SQLCipher have a single writer at a time. The prototype does not evaluate a centrally serialized writer or Rust service layer.

## Memory and storage (large scenario)

MiB, rounded. PSS is a sum of readable processes owned by the benchmark OS user, including Python and PostgreSQL processes, not engine-only RAM. Sampling every 100 ms can miss spikes; particularly the shortest PostgreSQL runs may complete before a useful sample. Not a desktop startup/memory metric.

| Metric                       |     SQLite |  SQLCipher | PostgreSQL |
| ---------------------------- | ---------: | ---------: | ---------: |
| Observed idle PSS            |      30.50 |      38.04 |      85.90 |
| Highest sampled workload PSS |      48.69 |      94.75 |      99.54 |
| Database bytes               | 26,533,888 | 27,021,312 | 69,752,499 |
| Backup bytes                 | 26,533,888 | 25,825,280 |  3,197,223 |
| Backup seconds               |      0.049 |      0.225 |      0.261 |
| Restore + validation seconds |      0.235 |      0.248 |      0.501 |

PostgreSQL database size excludes other cluster/WAL overhead; SQLite sizes are checkpointed main files. PostgreSQL dump is compressed logical data and rebuilds indexes, whereas SQLite uses a page copy and SQLCipher an encrypted export. Backup/restore times and sizes are descriptive, not comparable measures of complete encrypted backup pipelines. Backups were taken with no concurrent workload and restored in the same environment. SQLite/PostgreSQL have no external encryption in this prototype, SQLCipher uses the same raw key for the export; this is not portable key recovery evidence.

## Interpretation and recommendation

- PostgreSQL wins throughput and generally write-tail latency in this particular workload. Its local server lifecycle, native installer/update distribution, role configuration, major-version upgrades and recovery add product complexity. It does not eliminate application-level key management, backup encryption or branch conflict resolution. Do not claim PostgreSQL is categorically faster for all shop operations.
- SQLite has the lowest observed idle memory, very fast indexed reads and small checkpointed files, with less deployment complexity. Its tested version differs from SQLCipher and is below the upstream WAL-reset fix floor; this result is not endorsement of that version for production. Use a verified fixed version if selected.
- SQLCipher's full database encryption is a meaningful product benefit compared with selected encrypted columns. It was slowest at eight simultaneous workers, had substantial write-tail latency, and memory grew under the large workload. It still handled all synthetic operations without errors. Differences in SQLite version, bindings and configurations mean the ratios cannot isolate encryption cost. This experiment tests functioning encryption and wrong-key rejection, not cryptographic sufficiency or absence of all plaintext artifacts.
- Prefer SQLCipher as a **conditional evaluation candidate** for M1 over switching to PostgreSQL solely for throughput. A shop workload uses far fewer operations than this saturation benchmark, but the physical target device remains untested. Retain SQLite with AES-GCM field encryption as the simpler fallback if SQLCipher fails native packaging, security/license review, or agreed target workload performance gates. PostgreSQL remains a valid alternative if real concurrent-write demand or deployment goals justify a separately managed database service.

## Before production selection

1. Assess the actual Rust binding, native SQLCipher build/crypto dependencies, security updates, licenses and notices; verify Windows x64 and both macOS architectures and supported minimum OS versions. Test actual installer sizes rather than deriving them from Linux packages or the benchmark image.
2. Repeat on real Core i3 x64 under representative data, reporting queries, contention and a shared writer design. Measure complete application startup/memory separately against the M0 contract. Compare SQLite and SQLCipher built from comparable engine versions with equivalent encryption/security goals.
3. Validate concurrent backups, crash recovery, key-store access, wrong-key/tampered/truncated backup behavior, cross-platform recovery and full row correctness as part of agreed M1 acceptance. Database encryption does not substitute for encrypted portable backups or key recovery.

The owner subsequently selected SQLCipher as the conditional engine candidate; see [ADR 0005](../adr/0005-m1-encrypted-database.md). The prototype itself did not modify production code, commit, or push.

## Native Rust feasibility (#30) — local ARM evidence, 2027-01-01

The scratch integration test in `src-tauri/tests/encrypted_database.rs` exercises the actual bundled native engine, without enabling product initialization or using shop data. Rust 1.101.0 on Apple Silicon reported SQLCipher Community 4.20.0, SQLite 3.54.1 and crypto provider OpenSSL 4.1.1 (1 Dec 2026). Encrypted reopen, wrong/missing/denied key rejection, plaintext rejection without replacement, WAL/main/SHM sentinel checks and transactional forward migration passed locally. The OS key-store round trip used a randomly generated synthetic key, an isolated Keychain account and cleanup. A separately ad-hoc signed test binary with a changed identifier could not read the key without UI interaction (OSStatus -25293); this is not a production-signed update test. Do not relax Keychain access controls; reopen the signing/update-continuity decision before dependent product work.

The lockfile selects `rusqlite` 0.43.0 (MIT), `rusqlite_migration` 2.9.0 (Apache-2.0), `libsqlite3-sys` 0.40.0 (MIT), `sqlcipher-src` 420.0.0 (SQLCipher BSD-3-Clause, SQLite public-domain blessing; the source package also includes LibTomCrypt notices), `openssl-sys` 0.9.119 (MIT), `openssl-src` 400.1.1 (wrapper MIT/Apache-2.0; bundled OpenSSL Apache-2.0), `security-framework` 3.7.0 and `security-framework-sys` 2.17.0 (MIT/Apache-2.0). The test explicitly requires the OpenSSL provider; no paid engine component is selected. Upstream license files and SQLCipher/OpenSSL embedded notices were inspected; a distributable notice inventory remains required when these feasibility-only dependencies become product runtime dependencies.

An OSV `querybatch` request on 2027-01-01 returned no matches for the fifteen newly locked crates at their exact versions. Native OpenSSL, SQLite and SQLCipher names/versions also returned no matches with the OSS-Fuzz ecosystem query, which is not comprehensive vendor advisory coverage. `cargo audit` was unavailable locally. Recheck native vendor advisories and the complete product dependency graph before declaring a security gate passed; absence of OSV matches is not proof of absence of vulnerabilities.

The Windows current-user DPAPI test and three-architecture native CI job selection are implemented but not executed on Windows x64 or macOS Intel locally. Native builds/tests for those architectures and release-binary dependency/packaging verification remain required (the tracer dependencies are `dev-dependencies`, so release builds do not link SQLCipher yet). The tracer currently passes the 32-byte random key via `database.key(None, key, false)`, which runs SQLCipher's default PBKDF2-HMAC-SHA512 KDF (256,000 iterations by default in SQLCipher 4) on every open/keyed connection; using a raw key (`x'...'`) would avoid that cost but is an explicit key-derivation decision deferred for the product/owner rather than changed here. This tracer does not prove production setup, backup/restore, minimum OS support, cross-account DPAPI denial, or target-device performance. The feasibility gate is **pending**, not approved for dependent engine-specific implementation.
