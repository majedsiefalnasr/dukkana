# M0 technical foundation close-out

Date: 2026-12-30. Scope: [M0 specification, issue #7](https://github.com/majedsiefalnasr/dukkana/issues/7) and integration branch `feature/m0-foundation` at `c29ad0044d27cddc8f313ba5dccad516172cb739` (including merged PR #24).

## Delivered scope

M0 provides the Tauri 2 desktop shell, React/TypeScript UI, Arabic/English locale selection and persistence, RTL/LTR direction, reduced-motion handling, release measurement command, Windows/macOS build and smoke workflows, native E2E workflows, repository safety foundations, and dependency/license evidence. The current app source is the shell and measurement/test infrastructure. A source search of `src/`, `src-tauri/src/`, and `scripts/` found no cashier, point-of-sale, inventory, customer, sales, supplier, or IMEI feature code. No shop-data schema, store, database, or business-data persistence was introduced in the reviewed source. The existing persisted value is the user's locale preference; the measurement command writes a technical measurement report. No real shop records, customer images, identity documents, or business-data fixtures were added.

The owner made the source repository public on 2026-12-30. That visibility decision does not clear binary distribution. No M0 installer or application bundle is authorized for distribution by this close-out; the remaining platform and notice gates are listed below.

## Automated evidence

- The baseline Desktop run [52673016221](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221) passed for source `d1fa037a570efd9dbbb1de66b07baf666e72c565`, which the baseline report identifies as the same source tree as integration merge `45c2995`. It built and smoke-checked Windows x64 and universal macOS, launched the macOS artifact on Intel and Apple Silicon, and ran native E2E test builds on all three runner targets. Detailed reports and limitations are in [m0-platform-baseline.md](m0-platform-baseline.md).
- The baseline runner measurements are hosted-runner evidence only. Windows Server 2025 reported 850.96 ms spawn-to-readiness and 69,701,632 bytes private working set at 30 seconds idle; its callback target was met. macOS 15.8.3 reported 361.46 ms on ARM and 975.71 ms on Intel, with the callback target not met on either; macOS physical footprint was unavailable. None measured first launch after boot or a ten-launch average.
- The baseline native E2E logs passed locale, persistence, digits, simulated offline/restart, and simulated reduced-motion checks on Windows and both macOS architectures. They did not physically disconnect a device, change the OS motion preference during a hands-on session, or provide by-eye visual evidence.
- PR #21 (#13) passed 9/9 checks before merge. PR #22 (#12) passed its checks before merge. PR #23's corrected desktop path detector passed 10/10 checks at `3c896fcbc26385111a587fec1d75ce34301ca2d5`. PR #24 at `b3a079cac84475a033907ab7279c66ad5836e484` passed 11/11 checks: [Desktop run 52842740921](https://github.com/majedsiefalnasr/dukkana/actions/runs/52842740921) and Secret safety runs [52842741017](https://github.com/majedsiefalnasr/dukkana/actions/runs/52842741017) and [52842735102](https://github.com/majedsiefalnasr/dukkana/actions/runs/52842735102). After PR #24 merged, integration PR #17 at `c29ad0044d27cddc8f313ba5dccad516172cb739` passed 11/11 checks, including `Desktop required`: [Desktop run 52844291730](https://github.com/majedsiefalnasr/dukkana/actions/runs/52844291730) and Secret safety runs [52844291542](https://github.com/majedsiefalnasr/dukkana/actions/runs/52844291542) and [52844282160](https://github.com/majedsiefalnasr/dukkana/actions/runs/52844282160). These CI results do not replace alpha device validation.
- PR #24's first docs-only run verified the path filter: `Detect code changes` and both secret scans passed; Windows build/smoke, macOS universal build, Native E2E, and macOS architecture smoke skipped. The skipped matrix jobs appeared with literal `${{ matrix.* }}` names. To give branch protection one stable Desktop context, `.github/workflows/desktop.yml` adds an always-run `Desktop required` job: it requires the detector to pass, all desktop jobs to pass when code changed, and all desktop jobs to skip when only documentation changed. The aggregate's code-change path passed in commit `542f1a9` with all 11 PR checks successful: [Desktop run 52839711045](https://github.com/majedsiefalnasr/dukkana/actions/runs/52839711045) and [Secret safety runs 52839710974](https://github.com/majedsiefalnasr/dukkana/actions/runs/52839710974) and [52839705366](https://github.com/majedsiefalnasr/dukkana/actions/runs/52839705366). This evidence snapshot does not include a hosted docs-only run after the aggregate was added. The earlier docs-only run did not re-run or newly prove the skipped build/E2E jobs.

## Unverified work and distribution gates

The following remain open; none were reported as passed:

**Alpha validation**

- Hands-on WebKit/WebView2 visual and motion review, including normal and reduced motion.
- Actual offline startup, network disconnect/reconnect, and actual OS reduced-motion changes on Windows and macOS, with multiple testers on representative devices.
- Runtime checks on Windows 10 22H2 and macOS 13.3 minimum versions.
- A complete physical Mac baseline: first launch after boot, ten consecutive launches, and reliable physical-footprint attribution or an explicit unavailable/manual result.

**Before M3/M4**

- Performance measurements on a real Core i3 x64 reference computer.

**Before binary distribution, including alpha**

- A self-contained third-party notice bundle, `bundle.resources` mapping, and inspection of final Windows and macOS bundles/installers.
- Verify application Corresponding Source, including matching source and build/install scripts, and the release source offer where applicable.
- Resolution of the `WebView2LoaderStatic.lib` AGPL-3.0 Corresponding Source/System Library question, plus exact MSVC runtime and NSIS distribution terms.
- For objc2, retain the selected full MIT/Zlib/Apache-2.0 texts and resolve the upstream uncertainty about distributing Apple SDK-derived bindings.
- `eastasianwidth@0.2.0` is WebdriverIO tooling rather than an app runtime dependency. The retained upstream MIT evidence covers the maintainer's identified contributions, but coverage for all pre-0.2.0 contributors is not established. Issue #12's closure comment recorded this gap among alpha binary-distribution blockers; keep that classification until the owner re-scopes it or contributor coverage is established.

**Repository safety follow-up**

- GitHub's private-vulnerability-reporting API currently reports `enabled: true`. No report was submitted, so end-to-end reportability has not been verified.

See [m0-dependency-review.md](m0-dependency-review.md), [repository-safety-review.md](repository-safety-review.md), [upstream license evidence](third-party-licenses/upstream-license-sources.md), [npm inventory](third-party-licenses/npm-post8-inventory.md), and [research/m0-distribution-gates.md](research/m0-distribution-gates.md) for source evidence and exact open questions. This close-out is not legal advice and grants no binary-distribution clearance.

## Re-estimation from M0 delivery data

The tracking evidence establishes calendar cycle time, not person-days. Issue #7 was opened at `2026-12-29T18:31:14Z`; issues #8–#14 were created between `18:48:20Z` and `18:49:00Z`. PRs #21 and #22 merged at `2026-12-30T19:49Z`; PR #23 merged at `20:11:21Z`. This interval includes parallel work, CI queue and run time, review, and waiting. GitHub does not record contributor hours or role allocation for this milestone, and commit counts are not a defensible substitute.

**Provisional forecast:** estimate one engineer's working days for the scoped milestone work, excluding external review/approval waits and reporting M10's two-week pilot elapsed time separately. The M0 evidence shows that the new stack needs cross-platform build/smoke coverage, native E2E and measurement, plus separate security and license evidence. Those drivers justify a 20–60% planning allowance over the pre-M0 estimates for M1–M4, M7 and M8; 25–75% for M5/M6; and 50–125% for M9/M10. These are explicit judgment ranges, not statistical calibration from M0 cycle time. The estimates assume the current React/Tauri direction and current milestone descriptions.

| Milestone                  | Previous provisional days | M0-informed working-day range | Main uncertainty                                                            |
| -------------------------- | ------------------------: | ----------------------------: | --------------------------------------------------------------------------- |
| M1 server and database     |                        15 |                         18–24 | Migration and backup scope, Windows/macOS key-store integration             |
| M2 security                |                        10 |                         12–16 | Threat-model depth, auth and role test matrix                               |
| M3 maintenance             |                        15 |                         18–24 | Workflow and approval edges, reference-device performance gate              |
| M4 cashier and inventory   |                        25 |                         30–40 | Data integrity, device/barcode coverage, financial edge cases               |
| M5 cash box and wallets    |                        12 |                         15–20 | Reconciliation and close-out scenarios                                      |
| M6 customers and messaging |                         8 |                         10–14 | Android/SMS integration and delivery behavior                               |
| M7 reports                 |                        10 |                         12–16 | Export fidelity and report validation                                       |
| M9 release preparation     |                        10 |                         15–22 | Signing, platform installers, notice and update requirements                |
| M10 hardening and launch   |                         8 |                         12–18 | Security/legal review and pilot findings; two-week pilot elapsed separately |
| M8 branches (v2)           |                        20 |                         24–32 | Sync conflict model and multi-device validation                             |

The resulting M1–M7, M9 and M10 engineering forecast is 142–194 working days, excluding the M10 pilot's elapsed time. The Android spike is 3–5 working days. These ranges replace the old single-number placeholders in [PLAN.md](PLAN.md), but remain a planning recommendation rather than an approved baseline. Capture person-hours by ticket and role, then revise each range during `/grill-with-docs` before its milestone begins.

## Repository settings and approvals

On 2026-12-30, after the owner's approval, branch protection was applied to both `main` and `develop`. Both rules require pull requests and the `Desktop required` and `secret-scan` checks, with no minimum approval count, and are enforced for administrators. Force pushes and branch deletion are disabled. Up-to-date branches are not required (`strict: false`). Repository settings keep merge commits enabled and disable squash and rebase merges. GitHub API read-back verified the settings on both branches.
