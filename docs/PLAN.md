# Dukkana: Project Plan

## Foundation
- **Name:** Dukkana (دكانة), a general shop-management app (point of sale, inventory, cash box, maintenance, reports). Not limited to maintenance.
- **License:** GNU Affero General Public License v3.0 (AGPL-3.0). The owner made the source repository public on 2026-12-30 after the initial M0 repository review. The recorded review has limits and later commits may require a refresh; see `docs/repository-safety-review.md` and `docs/m0-dependency-review.md`. Remaining third-party license, notice, and native-component questions are not binary-distribution clearance. AGPL-3.0 is an OSI-approved open-source license; third-party dependencies and code contributions must be reviewed for compatibility.
- **Clean room:** code is written from scratch. Nothing is copied from the original project `Ahshika/FixTrack` (it has no license for reuse). Ideas only.
- **Secrets:** customer data, images, national IDs, and settings stay outside the repo. A strict `.gitignore` and a secret scan run before every push. Any Firebase or encryption key is stored as a placeholder.

## Provisional decisions
These decisions are the initial direction, not final. Before each milestone we run `/grill-with-docs`, discuss its scope, decisions, and acceptance criteria, then update this plan and turn the agreed scope into specs and tickets. Accepting the direction does not mean the details of each milestone are settled.

| Topic | Provisional decision | Reason |
|---|---|---|
| Server | The shop computer (Mac or Windows). The app runs the server, and phones connect over the same Wi-Fi | Keeps data local |
| Server language | Rust inside Tauri (no extra runtime) | Smaller size, better performance, mature crypto and SQLite libraries (ADR 0002) |
| Mobile | Android only until M9 | iOS needs a Mac and an Apple account; added if requested |
| Platforms | Windows 10 22H2/11 x64 and macOS 13.3+ universal (Intel and Apple Silicon) from day one, then Android, then iOS later | Windows 10 22H2 is retained as a target despite end of support; CI builds Windows x64 and both macOS architectures |
| Branches (M8) | After the first release (v2) | Syncing between branches is the hardest part |
| Authentication | TOTP first with recovery codes; Passkey once an HTTPS domain exists | Passkey requires HTTPS and a domain |
| Customer tracking page | On a dedicated domain; start with the local network | No dependency on Firebase |
| Signing | Review Apple Developer and Windows code-signing options in M9; do not assume a free certificate is available | Paid options may not fit the budget, and free open-source signing programs have eligibility criteria and require acceptance |
| Local and paid services | Local shop use and local-network features stay available without subscription limits; cloud backup and multi-branch sync may be paid services | Keep core shop operations usable locally while charging for ongoing hosted infrastructure. Cloud services, data protection, and licensing need a separate review before implementation |
| UI | React + TypeScript + shadcn/ui + motion inside Tauri 2 (replaces Flutter) | Better look and performance in the comparison, motion written with `motion`, RTL Arabic support (ADR 0002) |
| First-launch language | An English OS locale selects English; all other locales select Arabic. An explicit user selection is persisted and takes precedence on later launches. Use Latin digits in both locales. | Prioritize Arabic for the target market while making English Windows setups usable. Latin digits match common barcodes and device identifiers. |
| Desktop application identifier | `io.github.majedsiefalnasr.dukkana` | Does not require owning a domain; set before M0 bundles and signing identities are created. |
| Storage | SQLite + AES-GCM for sensitive fields; key in Keychain (macOS) / DPAPI (Windows) | Simplest start; SQLCipher evaluated in M10 |
| Performance (acceptance) | Reference device: Core i3 with 4 to 8 GB RAM; startup under 2 seconds; 60 frames per second without jank; memory under 200 MB as a provisional goal with platform-specific metrics | M0 establishes measurable per-platform baselines; callback timing is a motion proxy, and measurements run on x64 hardware for the reference-device decision |
| Motion rules | Animate only `transform` and `opacity`; respect the OS "reduce motion" setting; test every motion on WebView2 (Windows) and WebKit (macOS) | The two engines render pages slightly differently |
| Windows test environment | Builds and automated native checks in CI; visual checks in Parallels are deferred to alpha validation; performance measured on real x64 hardware | An Apple Silicon VM runs Windows ARM, which is visual evidence only and not x64 performance evidence |
| Development method | Matt Pocock skills (grill-with-docs, then to-spec, to-tickets, tdd, code-review, pr, retro) | Clear vertical tickets |

## Milestones
| # | Stage | Estimated working days | Acceptance criteria |
|---|---|---|---|
| M0 | Technical foundation only: repository foundation and AGPL-3.0 license, ADRs, CI (typecheck/test/build for Windows x64 and macOS universal), empty Tauri shell with an RTL-capable structure, OS-locale-based Arabic/English setup with persisted user choice, and a performance measurement tool | 8 (provisional) | CI green on Windows x64 and universal macOS; built-app smoke checks pass on Windows and on both Intel and Apple Silicon macOS runners; language switching reverses direction and persists after restart; native CI E2E covers simulated offline and reduced-motion conditions; CI measurement evidence and all unverified device checks are recorded; no cashier features or business-data storage. Hands-on visual, minimum-OS, real offline, native preference and local Mac baseline checks are alpha validation gates, not M0 completion criteria. |
| M1 | Server and database: new table design, migrations, Rust server inside Tauri, AES-GCM encryption with a key in Keychain/DPAPI, audit log, backups | 18–24 | Migration tests and backup restore tests pass |
| M2 | Security: Argon2id, TOTP and recovery codes, hashed sessions, account lockout and rate limiting, roles and permissions per endpoint | 12–16 | Every endpoint tested with every role |
| M3 | Maintenance: device intake, stages as a state machine, spare parts, technician and commission, customer approval, delivery with a code, warranty | 18–24 | Every stage transition tested |
| M4 | Cashier and inventory: items and barcodes, IMEI, stock movements, suppliers and purchases, sales, returns, credit sales | 30–40 | Calculations in piasters (no rounding errors) |
| M5 | Cash box and wallets: shifts, expenses, end-of-day close and discrepancies, wallets and commissions | 15–20 | Drawer total matches the movements |
| M6 | Customers and messaging: customer profile and balance, WhatsApp via `wa.me`, SMS on Android, reminders without duplicates | 10–14 | No message is sent twice |
| M7 | Reports: owner dashboard, sales, maintenance, and profit reports, Excel and PDF export, Excel import | 12–16 | Matches a manual calculation |
| M9 | Release preparation: Win/Mac/Android apps, signing, installer, automatic updates | 15–22 | Clean install with no warnings |
| M10 | Hardening and launch: security review, vulnerability scan, load test, restore tests, data protection law review (Law 151 of 2020), two-week pilot | 12–18 | Security report with no high-severity issues, and a working pilot shop |
| M8 | Branches (v2) | 24–32 | Sync and conflict tests |

**Total v1 estimate:** M1–M7, M9 and M10 currently sum to a provisional range of 142–194 engineering working days, excluding M10's two-week pilot elapsed time. This M0-informed planning range is not an approved baseline. M0 had no person-hour tracking, so the range is a judgment-based allowance for the cross-platform, native-test, security/licensing, and release-validation work observed in M0, not a statistical conversion of its calendar cycle time. Before each milestone, capture hours by ticket and role and revise the range during `/grill-with-docs`; report the M10 pilot's elapsed time separately. The separate Android spike is provisionally 3–5 working days.

## Dependency order
M0 ← M1 ← M2 ← (M3, M4) ; M5 ← M4 ; M6 ← M3 ; M7 ← M3, M4, M5 ; M9 ← all features ; M10 ← M9

## M0 measurement definitions
- **Startup:** measure from process start until the sidebar is rendered, fonts are loaded, the selected language and direction are applied, and the first input is accepted. Record the first launch after a device boot and the average of 10 consecutive launches.
- **Memory:** record platform-specific quantities after 30 seconds idle. Windows uses private working set. macOS uses physical footprint measured by an external helper if process attribution proves reliable; otherwise document the metric as unavailable/manual. Do not compare these quantities directly. Keep 200 MB as a provisional goal until platform-specific budgets are reviewed.
- **Motion:** record `requestAnimationFrame` callback intervals as an approximation, not as displayed-frame times. In the fixed scenario, target 95% at or below 20 ms and no callback interval above 50 ms. Respect OS reduce motion; use OS tracing before M3 or M4 if displayed-frame evidence is needed.
- The release application exposes `--measure` and writes a JSON report. CI records results without failing on machine-sensitive performance thresholds.
- The CI measurement reports and unsuccessful local Mac attempts are recorded in [the M0 platform baseline](m0-platform-baseline.md); a complete physical Mac baseline remains an alpha validation gate, including first launch after boot, ten consecutive launches, and the memory-attribution outcome. Measure on a real Core i3 x64 device before M3 or M4.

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
- [x] Initial M0 full-history, available Actions-log and dependency reviews are recorded at specific snapshots; the owner made the source repository public on 2026-12-30. See `docs/repository-safety-review.md` and `docs/m0-dependency-review.md` for scope and limits.
- [ ] Refresh the full-history and available Actions-log review against a current tree; recorded scans do not cover later commits, expired logs, or inaccessible refs.
- [ ] Before shops install Dukkana, decide whether Windows installation must work without internet; M0 uses the default WebView2 bootstrapper.
- [ ] Before alpha validation, verify Windows 10 22H2 and macOS 13.3 minimums where suitable devices are available; GitHub CI cannot prove these minimums.
- [x] Prototype comparison (done: React + Tauri 2 was chosen over Flutter; details in ADR 0002).
- [ ] Before alpha validation, perform visual and by-eye motion checks on macOS and Windows in Parallels; get a real x64 machine for performance measurements before M3 or M4.
- [ ] After M0: a short spike of Tauri 2 mobile on Android (3–5 working days, provisional) to prove build, runtime, and CI before any mobile feature starts.
- [ ] Before alpha validation, test real offline startup and actual OS reduced-motion behavior on Windows and macOS with multiple testers; the earlier prototype motion was never checked with a screen recording.
- [ ] `/setup-matt-pocock-skills` (tracker: GitHub Issues, labels, where the docs live).
- [x] M0: run `/grill-with-docs`; agreed scope and acceptance criteria are tracked in [GitHub issue #5](https://github.com/majedsiefalnasr/dukkana/issues/5). Next: turn the agreed scope into a spec and vertical tickets.
- [x] M0 primary-source research completed: [technical foundation findings and remaining questions](research/m0-technical-foundation.md).
