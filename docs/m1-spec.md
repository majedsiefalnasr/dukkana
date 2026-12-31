# Spec: M1 server and encrypted database foundation

Parent: #28 — M1: Server and encrypted database foundation.

## Problem Statement

Dukkana currently has a working desktop shell with language preferences and technical measurements, but cannot persist shop data, recover it after a device failure, or provide the shared Rust services needed by future shop operations. A shop owner needs a local, offline-capable foundation that protects their records, survives updates and interruption, and can be backed up and restored on a replacement Shop Computer without depending on an internet service. The foundation must not expose shop data to other devices before authentication and authorization are implemented. It must work on the supported desktop platforms and remain practical for affordable computers.

## Solution

Build a technical foundation that provides one encrypted local database per installation, reliable forward migrations, operating-system-protected keys, portable encrypted Backups, safe Restore, an Audit Log, and shared Rust services. A desktop user can establish protection on first launch, recover an existing Backup instead of creating new data, see database and backup status, create manual Backups, configure the destination for daily automatic Backups and restore from a verified file. Errors preserve existing data and explain next steps. The product HTTP server runs only on loopback and exposes a minimal health check; shop data management uses Tauri IPC. SQLCipher Community is the owner's conditional engine selection following the synthetic comparison, not an unconditional production approval. Validate the engine and recovery design before building the rest of the foundation. No shop business features or real shop data are introduced in M1.

## User Stories

### Setup and database lifecycle

1. As a shop owner, I want Dukkana to initialize a protected local database for one shop, so that future shop records have a secure home.
2. As a shop owner, I want to choose between a new installation and Restore on the first launch, so that moving to a replacement Shop Computer does not require initializing unrelated data first.
3. As a shop owner, I want Local Use without an internet connection or Cloud Service, so that work is not dependent on external availability.
4. As a shop owner, I want database files outside the application installation directory, so that routine application updates do not overwrite my records.
5. As a shop owner, I want a clear database status and supported schema version, so that I can tell whether Dukkana is ready or requires recovery.
6. As a shop owner, I want a second launch to focus the existing application rather than start a competing database manager, so that two processes cannot interfere with my data.
7. As a shop owner, I want the database and server to stop safely when I quit Dukkana, so that there is no independently running service to manage.
8. As a shop owner, I want initialization interrupted by a crash to be recoverable, so that I do not encounter an inconsistent key/database pair or silently lose an existing database.

### Protection and key management

9. As a shop owner, I want the whole database encrypted at rest, so that a copied database file does not expose my shop records.
10. As a shop owner, I want encryption to be mandatory, so that a failure cannot silently downgrade storage to plaintext.
11. As a shop owner, I want normal launches to use operating-system-protected key access, so that I do not have to enter a long recovery secret every day.
12. As a Windows user, I want database keys protected for my OS user through DPAPI, so that copying the protected key blob alone does not normally unlock the database on another machine.
13. As a macOS user, I want database keys stored in Keychain, so that the application does not keep plaintext keys in configuration files.
14. As a shop owner, I want data protection to survive normal application restarts and updates, so that an update is not treated as a new shop.
15. As a shop owner, I want a randomly generated Data Recovery Key and clear instructions to save it before using a new database, so that I can recover if the original Shop Computer is lost.
16. As a shop owner, I want to confirm that I have saved my Data Recovery Key, so that I do not proceed unknowingly without a recovery mechanism.
17. As a shop owner, I want an explanation that loss of both usable device key access and the Data Recovery Key may make recovery impossible, so that I understand my responsibility for the secret.
18. As a shop owner, I want to retrieve a lost Data Recovery Key from the original working device only when trustworthy verification is available, so that recovery is possible without exposing the key to other people using the app.
19. As a shop owner, I want unavailable, denied or incorrect key-store access to stop protected operations and show recovery options, so that an existing database is never replaced by an empty one automatically.
20. As a shop owner, I want keys excluded from logs, settings and diagnostics, so that routine troubleshooting does not disclose secrets.
21. As a maintainer, I want key and format identities to be distinguishable and previously created Backups to remain recoverable with their corresponding keys, so that later key-management changes can be introduced without silently invalidating backups.
22. As a shop owner, I want clear boundaries of at-rest protection, so that I do not mistake database encryption for protection against a compromised running OS, employee permissions, or network security.

### Schema evolution and concurrency

23. As a shop owner, I want the latest supported schema initialized on a clean installation, so that it is ready for future features.
24. As a shop owner, I want compatible older schemas migrated in order, including upgrades that skip application releases, so that existing data is retained.
25. As a shop owner, I want a verified Safety Backup before an upgrade of an existing database, so that a failed migration does not remove my recovery option.
26. As a shop owner, I want failed migrations to stop normal access and preserve a recoverable state, so that partially upgraded data is not treated as ready.
27. As a shop owner, I want an older application to refuse a newer unsupported schema, so that accidental downgrade does not corrupt it.
28. As a future shop operator, I want related records written transactionally and relationships validated, so that partial business operations cannot become persisted records.
29. As a future shop operator, I want concurrent reads and coordinated writes with bounded contention, so that multiple users can work without silently losing data.
30. As a shop owner, I want heavy database operations to run away from the render path, so that the application remains responsive.
31. As a maintainer, I want stable record identities, UTC timestamps and integer minor-currency-unit rules for future financial tables, so that later milestones share consistent data conventions without inventing their business schema now.

### Server and desktop transport

32. As a desktop user, I want data-management actions to use the app's native IPC, so that local use does not depend on an HTTP port or browser network permission.
33. As a maintainer, I want an embedded server to start with Dukkana and report minimal health, so that the HTTP transport is proven before mobile features.
34. As a shop owner, I want the server unavailable to other devices in M1, so that unauthenticated network clients cannot access shop data.
35. As a maintainer, I want shared Rust services rather than duplicated rules for IPC and future HTTP endpoints, so that subsequent clients use consistent validation and transactions.
36. As a shop owner, I want a clear failure state when server startup fails, so that the application does not claim that the server is available when it is not.

### Backup creation and management

37. As a shop owner, I want to create a Backup manually, so that I can protect the latest records before maintenance or moving a device.
38. As a shop owner, I want a daily automatic Backup while Dukkana is running, so that I am not relying solely on memory to protect my data.
39. As a shop owner, I want a missed daily Backup attempted when the application next runs, so that shutting the computer down does not indefinitely skip protection.
40. As a shop owner, I want the last successful Backup timestamp and any failed attempt shown accurately, so that I know the actual state of my protection.
41. As a shop owner, I want a default local destination plus the ability to select a separate folder or external disk, so that Backups can survive loss of the main disk.
42. As a shop owner, I want a warning when Backups are stored on the same storage as the active database, so that I understand that they may be lost together.
43. As a shop owner, I want a missing or unwritable backup destination reported as a failure without silent fallback, so that an absent external drive is not mistaken for a successful Backup.
44. As a shop owner, I want the latest seven successful automatic Backups retained, so that I have a small history without unbounded automatic growth.
45. As a shop owner, I want old automatic copies pruned only after a new Backup has been verified, so that a failed attempt does not remove existing recovery options.
46. As a shop owner, I want manual and Safety Backups excluded from automatic pruning, so that important copies are not removed unexpectedly.
47. As a future shop operator, I want ordinary Backups to represent a consistent database snapshot during writes, so that routine protection does not require shutting down the shop.
48. As a shop owner, I want Backup files independently encrypted and portable, so that a copied external file does not reveal shop records or depend on the original OS key store.
49. As a shop owner, I want new Backup files verified before reporting success, so that incomplete or failed exports are not counted as valid restore points.
50. As a shop owner, I want temporary and failed backup artifacts kept protected and cleaned safely, so that working files do not reveal shop data or masquerade as usable Backups.
51. As a shop owner, I want disk-space and permission failures reported without modifying the current database, so that a backup failure does not destroy working data or previous verified Backups. A failure Audit Log event may be appended when writable.

### Restore and recovery

52. As a shop owner, I want to select a Backup and enter its Data Recovery Key on a replacement Shop Computer, so that I can recover independently of the old device.
53. As a shop owner, I want to move a supported Backup between Windows and macOS, so that replacing the computer does not lock me to its original OS.
54. As a shop owner, I want Restore to reject a wrong key, corrupted, truncated or tampered file, or unsupported backup/schema version before replacing current data, so that invalid input cannot destroy existing records.
55. As a shop owner, I want a clear warning and confirmation that Restore replaces the full data set rather than merges it, so that I understand that records after the selected snapshot will no longer appear in active data.
56. As a shop owner, I want a Safety Backup of the current valid data before Restore, so that the previous state can be recovered if needed.
57. As a shop owner, I want data operations paused while Restore or schema migration changes active storage, so that there are no writes into a partially restored database.
58. As a shop owner, I want a candidate database and its key validated before activation, so that restored data can actually be opened after the replacement.
59. As a shop owner, I want Restore interrupted by process exit to recover to a consistent old or new state, so that database data and key-store identifiers never become silently mismatched.
60. As a shop owner, I want an exceptional recovery path when the active database is damaged or its key unavailable, so that I can restore a usable Backup without discarding the old files automatically.
61. As a shop owner, I want exceptional Restore to preserve the old files and required sidecars, explain that they may not themselves be recoverable, and require confirmation, so that the application does not claim to create a valid Safety Backup of unreadable data.
62. As a shop owner, I want Restore blocked if the current state cannot be preserved for lack of space or permissions, so that urgent recovery does not worsen data loss.
63. As a shop owner, I want all successfully restored data to remain protected by the new device key store, so that a restored installation is as protected as a new one.
64. As a shop owner, I want failed Restore to leave the currently usable state intact or recoverable, so that a bad Backup does not create an unusable installation.

### Audit, UI and delivery quality

65. As a shop owner, I want significant initialization, key, migration, Backup, Restore and integrity events recorded, so that later investigations can explain important data-management operations.
66. As a maintainer, I want audit events to record UTC, operation, outcome and actor when known, so that M2 can attach identities without inventing user identities in M1.
67. As a shop owner, I want successful and failed actions recorded when the Audit Log is accessible without secrets or ordinary read/health noise, so that important events remain useful without exposing private information.
68. As a maintainer, I want limited secret-free diagnostic information when the database cannot be opened, so that failures can be diagnosed without pretending the Audit Log is writable.
69. As a shop owner, I want Restore to recover the snapshot's Audit Log and record a new restore event, so that active history is consistent with the restored records and the previous history remains in the Safety Backup where available.
70. As a shop owner, I want the application to append audit events without offering edits or deletions, so that routine UI use does not rewrite historical records.
71. As a shop owner, I want the Audit Log's limitations explained, so that I do not treat local append-only application behavior as an independent tamper-proof forensic record.
72. As an Arabic-speaking user, I want setup, recovery, database and backup controls in Arabic and RTL, so that I can operate them comfortably.
73. As an English-speaking user, I want the same flows in English, so that language choice does not restrict access to recovery.
74. As a shop owner, I want visible progress, actionable errors and responsive controls during long operations, so that I know whether an operation is complete, blocked or still running.
75. As a maintainer, I want a native feasibility gate before extensive engine-specific implementation, so that failed SQLCipher packaging, security, licensing or recovery requirements cause reconsideration rather than lock-in.
76. As a maintainer, I want repeatable Rust and native desktop tests in CI on Windows x64 and both macOS architectures, so that protected storage covers the actual shipped platforms rather than only mocks.
77. As a shop owner, I want meaningful performance checks without requiring purchase of a reference computer now, so that development can continue while honest physical-device validation remains an explicit gate.
78. As a project owner, I want reproducible dependency/license and security evidence and no real customer data in tests, so that technical progress does not imply distribution clearance or expose shop information.

## Implementation Decisions

- Scope: technical foundation only; one shop/database per installation in the OS app-data directory. Keep only database identity, migration history, required key/format metadata and audit events. Use synthetic fixtures to exercise persistence and performance. No future business-table predesign. Existing language and motion behavior stays intact.
- Engine: conditionally select SQLCipher Community via bundled `rusqlite` and compatible `rusqlite_migration`. Evaluate bundled crypto provider/native dependencies, exact linked versions and security fixes. Pin a validated stable Rust toolchain and use locked dependencies. Do not assume benchmark Python versions equal the Rust-linked engine. Never silently substitute unencrypted SQLite. Full encryption at rest replaces blanket per-field AES-GCM; additional protection requires a specific threat. Apply encryption before database use, verify that the linked engine supports it, and reject missing/incorrect keys or existing unencrypted/inconsistent storage. Protect sidecars and temporary data as well as main storage.
- Feasibility gate: timebox the initial vertical slice to 5–7 engineering working days within M1. Prove actual native encrypted DB use, real OS key-store round trips, an early Keychain update-continuity attempt with limits recorded, migration, consistent encrypted Backup/Restore and native building/running on Windows x64, macOS Intel and Apple Silicon; review exact dependencies, security, licenses, available performance evidence and candidate container. Resolve material blockers or reopen the engine/format decision with the owner before continuing dependent implementation. SQLite with field AES-GCM remains a candidate, not an automatic fallback. Physical-device performance remains conditional as described below.
- Database access: single owner process, centralized write coordination, appropriate WAL and durability settings, foreign keys enabled, transactional changes, bounded contention, blocking work away from async/render paths. Stable identifiers, UTC for persisted timestamps with local-time display and integer minor currency units for future financial records. Rust validates boundary input. Forward-only versioned migrations with pre-upgrade Safety Backup for existing data, explicit failures, and rejection of newer unsupported schemas. Avoid exposing partial schema state.
- Server: shared Rust services, desktop Tauri IPC, Axum/Tokio loopback-only HTTP with dynamically assigned port and minimal `/health` response; no shop information or mutation endpoints. No speculative CSP widening. Bound listener to loopback, validate relevant local HTTP boundaries and stop on application exit. Failures visible. Duplicate launch focuses existing window without another manager. No background service, LAN or mobile access in M1.
- Key management: separate database encryption and Data Recovery Keys and backup content keys. Use secure randomness and validated crypto implementations. Protect operating keys through macOS Keychain and Windows current-user DPAPI, with explicit integrity/error checks. Avoid logging or persisting plaintext secrets. Use OS verification for recovery-key re-display if trustworthy and validated; otherwise defer re-display until M2. M1 does not enforce shop-owner identity; OS account bounds local trust. Do not invent a custom crypto format to bypass a failed candidate; reopen decision. Key identity and version metadata allow old-format recovery; advanced rotation or revocation not an M1 feature.
- Portable Backups: one versioned authenticated encrypted container with consistent encrypted database snapshot and information needed to recover the protected database key on a replacement device. Evaluate age independently (library maturity, native builds, security review, tamper/truncation checks, key/format versioning and interoperability). Treat all inputs as untrusted; authentication of content is not proof of who created it. Compare `sqlcipher_export` with the encrypted-source/destination Online Backup API on the actual Rust engine under concurrent writes; no direct live-file copies. Choose only a verified safe method. Keep temporary files protected, bound resource use and validate the completed container before counting it as successful. The spec does not select an unverified format or key-wrapping implementation.
- Scheduling and retention: daily while running, catch up once due after restart, keep seven verified automatic backups, never prune on failure, keep manual and Safety Backups out of automatic pruning. Default local location and selectable independent destination, actionable failure on unavailable target with no silent success or fallback, last-success status and same-disk risk warning. Serialize conflicting maintenance actions. Ordinary Backups can overlap routine data work with consistent snapshot guarantees; Restore and migration suspend data operations.
- Restore: explicit full replacement, not selective import or merge. On first launch offer new protection setup or existing-backup restore. Validate format/supported schema, authenticated complete content, recovery key, staged database integrity and required migrations before activation. For existing valid data, verify Safety Backup; preserve old state and key association until staged activation is recoverable. On restart after interruption, recover coherently to old or new state; don't create a fresh database as a fallback. For unreadable data, preserve existing files and required sidecars as-is, explain limitations, confirm destructive replacement; block if preservation fails. Restore the snapshot's Audit Log and append a new restore event; later history survives only in the preserved prior state. Reprotect recovered keys with the target system's key store.
- Auditing: append-only through application-facing interfaces; record significant operation, result, UTC and available actor, redact secrets and sensitive field contents. Record failures where the database permits; limited separate diagnostic path otherwise. No claims of tamper resistance beyond application behavior; no M1 audit browser.
- UI: bilingual RTL-capable new setup/restore, database status, backup management and recovery flows using existing shell conventions. Display the last successful backup timestamp in local time in both languages. Explicit destructive confirmation and an understandable status/error/progress model. Do not retain secrets in ordinary UI state longer than needed. M1 cannot differentiate shop staff by account; permission enforcement is M2. Respect M0 accessibility, locale, Latin digits, reduced motion and performance contract.

## Testing Decisions

A good test asserts observable behavior at the highest useful seam, uses real encrypted scratch databases and verifies persisted state, not internal implementation calls. Prefer existing seams and a small number of new boundaries. Use synthetic fixtures only, isolate OS key-store entries by test identity and clean owned scratch resources. Fakes are appropriate for deterministic clock, permission failures or fault injection, not as evidence of actual engine encryption or platform key-store behavior. No tests should require real customer data or a production key.

- Primary Rust service integration seam: test new database, restart/reopen, actual encryption, wrong/missing/denied key, schema upgrade including skipped versions, rollback/recovery after failures, too-new schema, transactional invariants, foreign keys, coordinated concurrent reads/writes, duplicate ownership, backup and restore, and audit event state through the public service contract. Verify data equality and counts plus row-level assertions where needed, not only a success return.
- Native platform boundary seam: real Keychain and DPAPI round trips on macOS Intel/ARM and Windows x64; account scope and failure handling with synthetic keys. Attempt access continuity across application update early in the feasibility slice where the environment permits; report limits and reopen signing decision if necessary rather than weaken storage. Check actual linked SQLCipher version/policy, encrypted main/sidecar/temp file behavior and incorrect-key rejection. No mock substitution for native evidence.
- Backup/restore integration: verify daily schedule and catch-up, retention and fail-before-prune, manual/Safety Backup retention, unavailable or full target, backup during writes with a consistent snapshot, successful file verification, corrupted/truncated/tampered/unsupported files, wrong recovery key, cross-OS restores on fresh key stores using synthetic fixtures, Safety Backup, damaged-state preservation, interruption/restart at durable replacement boundaries, and consistent active data/key pairing. Verify no secrets or plaintext sensitive data in external backup, diagnostic output or stale transient artifacts; exercise failure paths and resource bounds. Crash-injection evidence is not proof of real power-loss behavior.
- HTTP integration: launch actual listener, assert minimal health response and no data endpoints, loopback-only binding, start/stop behavior, and failure handling. Do not use a route-only test as proof of listener exposure. Keep tests isolated from LAN and production endpoints.
- Frontend seam: use Vitest for observable React state, language/direction, input validation, destructive confirmation, progress, failure and recovery UI behavior, with controlled native responses. Test mandatory saved-key confirmation (including interrupted setup), denied/unavailable OS verification never revealing the recovery key, and local-time display of the last successful Backup in both locales using a non-UTC timezone. Follow existing locale, motion, format and measurement test patterns from M0.
- Desktop E2E: reuse existing built-app WebdriverIO native test pattern for both first-launch setup and first-launch restore, database status, manual/automatic backup settings and restore success/failure, locale switch and persisted direction, responsive heavy-operation state and existing offline/reduced-motion checks. Test-only automation must remain excluded from shipped builds. Native CI runs Windows x64 and both macOS architectures and retains test evidence for each architecture; include Rust test execution (not just formatting/Clippy/build), migration/fixture changes in CI selection and preserve existing M0 checks. Exchange portable synthetic fixtures across supported OSs to establish cross-platform restore evidence; a restore on the originating machine alone is insufficient.
- Performance: use 10,000 products, 25,000 customers, 250,000 historical sales, eight simulated clients and ten mixed operations/second for thirty minutes. Include transactional writes, indexed reads, simple aggregates and a concurrent backup scenario. Simple Rust/database operation p95 <=100 ms and p99 <=500 ms, zero lost/duplicate operations, integrity failures or contention errors. Separate normal load from stress saturation and report datasets, versions, durations, percentiles and resource measurement method. M0 startup/memory/motion contract remains informational unless a reproducible baseline supports a gate. Run on available Mac, constrained environments and CI, recording limits. Reference Core i3 x64/4–8 GB unavailable now; no purchase and no M1 engineering closure blocker solely due to its absence. Final physical-target performance evidence remains required before M3/M4; do not count Docker or CI as a physical i3 measurement.
- Acceptance: native feasibility/security/licensing gates and functional migration, backup, cross-platform restore, key-store, audit, server and UI tests pass; existing M0 checks remain green. Document failure/skipped evidence and unresolved risks. Hands-on minimum-OS, visual/offline/native preferences and other outstanding physical checks remain explicit Alpha gates per M0; any native update/key continuity gaps are recorded, with no real shop data until necessary safety, recovery and performance checks pass. Review actual lockfile and native components, notices and vulnerabilities; no unresolved material blockers. Do not claim binary distribution clearance from these tests.

## Out of Scope

- Actual maintenance, cashier, customer, inventory, accounting, reporting or multi-branch records/workflows; no real shop data.
- User accounts, passwords, TOTP, sessions, lockout, rate limiting, roles/permissions, account recovery, or LAN availability before M2; no claim of per-employee authorization in M1.
- Mobile features and Android spike in M1 (spike before first Android feature), iOS, cloud backup/synchronization, subscriptions, multi-shop switching, service running independently after app exit.
- Advanced audit viewer or forensic/tamper-evident external logging, selective restore or merging datasets, advanced key rotation/revocation, backward schema migrations, custom unreviewed cryptography, production deployment/signing or paid components without a separate decision.
- New reference hardware purchase, proof of minimum OS support from CI alone, and final production distribution clearance. Unavailable required physical gates remain tracked rather than passed.

## Further Notes

- Parent milestone: #28. The accepted grilling outcome, ADRs 0005–0007 and database comparison research are the source of decisions. This spec reflects the conditional SQLCipher selection, not unconditional validation; feasibility must precede dependent tickets.
- Planning estimate: 24–34 engineering working days including 5–7 feasibility days, excluding waits for unavailable reference hardware. Refine estimates from vertical slices and capture person-hours per ticket/role. No statistical forecast or promise of calendar completion.
- This is an approved-scope specification for ticket decomposition, not implementation or proof that acceptance checks already pass. Next: `/to-tickets` to create small vertical slices and explicit blocking dependencies. No production implementation until the specification and acceptance criteria are agreed.
