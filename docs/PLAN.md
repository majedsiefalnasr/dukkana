# Dukkana: Project Plan

## Foundation
- **Name:** Dukkana (دكانة), a general shop-management app (point of sale, inventory, cash box, maintenance, reports). Not limited to maintenance.
- **License:** Apache 2.0, public after M10. The repo stays private until then.
- **Clean room:** code is written from scratch. Nothing is copied from the original project `Ahshika/FixTrack` (it has no license for reuse). Ideas only.
- **Secrets:** customer data, images, national IDs, and settings stay outside the repo. A strict `.gitignore` and a secret scan run before every push. Any Firebase or encryption key is stored as a placeholder.

## Provisional decisions
These decisions are the initial direction, not final. Before each milestone we run `/grill-with-docs`, discuss its scope, decisions, and acceptance criteria, then update this plan and turn the agreed scope into specs and tickets. Accepting the direction does not mean the details of each milestone are settled.

| Topic | Provisional decision | Reason |
|---|---|---|
| Server | The shop computer (Mac or Windows). The app runs the server, and phones connect over the same Wi-Fi | Keeps data local |
| Server language | Rust inside Tauri (no extra runtime) | Smaller size, better performance, mature crypto and SQLite libraries (ADR 0002) |
| Mobile | Android only until M9 | iOS needs a Mac and an Apple account; added if requested |
| Platforms | Windows x64 and macOS universal (Intel and Apple Silicon) from day one, then Android, then iOS later | One codebase via Tauri 2; Windows and macOS builds run in CI |
| Branches (M8) | After the first release (v2) | Syncing between branches is the hardest part |
| Authentication | TOTP first with recovery codes; Passkey once an HTTPS domain exists | Passkey requires HTTPS and a domain |
| Customer tracking page | On a dedicated domain; start with the local network | No dependency on Firebase |
| Signing | Apple Developer and Windows Code Signing in M9 | Cost; decided before then |
| Subscriptions | Postponed | The project is open source |
| UI | React + TypeScript + shadcn/ui + motion inside Tauri 2 (replaces Flutter) | Better look and performance in the comparison, motion written with `motion`, RTL Arabic support (ADR 0002) |
| Storage | SQLite + AES-GCM for sensitive fields; key in Keychain (macOS) / DPAPI (Windows) | Simplest start; SQLCipher evaluated in M10 |
| Performance (acceptance) | Reference device: Core i3 with 4 to 8 GB RAM; 60 frames per second without jank; app opens in under 2 seconds; memory under 200 MB | Numbers change after the first measurement; measurements run on x64 only |
| Motion rules | Animate only `transform` and `opacity`; respect the OS "reduce motion" setting; test every motion on WebView2 (Windows) and WebKit (macOS) | The two engines render pages slightly differently |
| Windows test environment | Parallels on Mac for visual checks, builds in CI; performance measured on real x64 hardware | An Apple Silicon VM runs Windows ARM, which is fine for visual checks but not x64 performance |
| Development method | Matt Pocock skills (grill-with-docs, then to-spec, to-tickets, tdd, code-review, pr, retro) | Clear vertical tickets |

## Milestones
| # | Stage | Estimated working days | Acceptance criteria |
|---|---|---|---|
| M0 | Technical foundation only: repo, license, ADR, CI (typecheck/test/build for Windows x64 and macOS universal), empty Tauri shell with an RTL screen, Arabic/English setup, and a performance measurement tool | 8 (provisional) | CI green on Windows and macOS, and measurements recorded; no cashier features and no business data storage |
| M1 | Server and database: new table design, migrations, Rust server inside Tauri, AES-GCM encryption with a key in Keychain/DPAPI, audit log, backups | 15 | Migration tests and backup restore tests pass |
| M2 | Security: Argon2id, TOTP and recovery codes, hashed sessions, account lockout and rate limiting, roles and permissions per endpoint | 10 | Every endpoint tested with every role |
| M3 | Maintenance: device intake, stages as a state machine, spare parts, technician and commission, customer approval, delivery with a code, warranty | 15 | Every stage transition tested |
| M4 | Cashier and inventory: items and barcodes, IMEI, stock movements, suppliers and purchases, sales, returns, credit sales | 25 | Calculations in piasters (no rounding errors) |
| M5 | Cash box and wallets: shifts, expenses, end-of-day close and discrepancies, wallets and commissions | 12 | Drawer total matches the movements |
| M6 | Customers and messaging: customer profile and balance, WhatsApp via `wa.me`, SMS on Android, reminders without duplicates | 8 | No message is sent twice |
| M7 | Reports: owner dashboard, sales, maintenance, and profit reports, Excel and PDF export, Excel import | 10 | Matches a manual calculation |
| M9 | Release preparation: Win/Mac/Android apps, signing, installer, automatic updates | 10 | Clean install with no warnings |
| M10 | Hardening and launch: security review, vulnerability scan, load test, restore tests, data protection law review (Law 151 of 2020), two-week pilot | 8 | Security report with no high-severity issues, and a working pilot shop |
| M8 | Branches (v2) | 20 | Sync and conflict tests |

**Total v1 estimate:** the current number is provisional and based on older estimates. It is not an approved baseline for the new stack. We re-estimate every stage after M0, once we have real measurements.

## Dependency order
M0 ← M1 ← M2 ← (M3, M4) ; M5 ← M4 ; M6 ← M3 ; M7 ← M3, M4, M5 ; M9 ← all features ; M10 ← M9

## Quality rules
- Before each milestone, run `/grill-with-docs`, settle its scope, decisions, and acceptance criteria, then write the spec and tickets.
- Do not start implementing a milestone until its spec and acceptance criteria are agreed.
- Every change goes through a Pull Request and review before merging.
- Every architectural decision is recorded as an ADR under `docs/adr/`.
- Every stage ends with a report: what was tested, what was not covered, and the decisions made.
- No real data in tests.
- Tickets are vertical slices (tracer bullets), not horizontal layers.

## Open items
- [ ] Confirm the "Dukkana" trademark in the Egyptian trademark register.
- [x] Prototype comparison (done: React + Tauri 2 was chosen over Flutter; details in ADR 0002).
- [ ] Set up Parallels on Mac for visual checks, and get a real x64 machine for performance measurements.
- [ ] After M0: a short spike of Tauri 2 mobile on Android (about 2 days, provisional) to prove build, runtime, and CI before any mobile feature starts.
- [ ] Check motion by eye on Windows and macOS (the prototype was never checked with a screen recording).
- [ ] `/setup-matt-pocock-skills` (tracker: GitHub Issues, labels, where the docs live).
- [ ] M0: run `/grill-with-docs`, then turn the agreed scope into a spec and tickets.
