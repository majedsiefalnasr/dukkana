# Pre-publication repository safety review

Historical snapshot review date: 2026-12-29. Integration baseline: `7a729e9`. The fresh remote snapshot then included PR #15 (head `0db62f7`) and PR #16 (head `8fcc844`), before their review fixes and integration. Its findings are retained below as historical evidence; see the 2026-12-30 refresh for current CI and log-scan results. This is evidence for the owner's separate visibility decision. The repository remains private.

| Area | Finding | Remaining action |
| --- | --- | --- |
| Remote Git history | A fresh mirror clone contained 16 advertised refs and 22 unique commits, including both PR head and generated merge refs. Gitleaks 8.30.1 scanned all refs, including separate merge-parent diffs; exit 0, no leaks found. The 37 unique historical paths include source, manifests, lockfiles and three icon files; the path-name check found no matches for customer-data/national-ID directories, environment files, credentials, database or key files. | Repeat on a fresh mirror after integration, including all advertised refs. Review binary content and any findings privately, rotate exposed credentials, and remediate history before publication. |
| Local Git history and files | The local all-ref scan (including local checkpoint refs) and working-tree scan both exited 0 with Gitleaks 8.30.1. | Repeat against the final publication candidate, including new files. Local tool checkpoint refs are not publication refs; do not publish them. |
| GitHub Actions | The three available runs and six completed job logs were reviewed as described below. The redacted log scan exited 0. | Repeat after review fixes and integration; inspect downloadable build artifacts before publication. Remove unsafe logs/artifacts and rotate exposed credentials if necessary. |
| Dependencies | The original #8 snapshot is refreshed for #9–#11 in `docs/m0-dependency-review.md` as of 2026-12-30 at `45c2995`, including updated lockfile integrity checks, package license expressions, bundled Cairo fonts, and the Cairo OFL-1.1 text. | Before public source visibility, complete source-level compatibility/notice review and obtain the owner's visibility decision. Before any binary distribution, including alpha, resolve the WebView2 static-loader/AGPL Corresponding Source question, verify MSVC runtime and NSIS payloads, inspect final bundles, and ship the complete applicable notices. |
| Reporting | The repository was private and the private vulnerability reporting endpoint returned HTTP 404. The security policy documents the intended reporting form and existing private collaborator channel. | The owner must confirm a working private route and enable/verify GitHub private vulnerability reporting when available. |

Secret scan commands (use a separate temporary mirror, not the application working tree):

```sh
gitleaks git --redact=100 --no-banner --log-opts='--all --full-history --diff-merges=separate' /path/to/mirror.git
gitleaks dir --redact=100 --no-banner .
```

A clean scan means the scanner found no matching secrets. It cannot prove the absence of sensitive data, secrets outside its rules, binary customer documents, inaccessible refs, deleted logs or external copies. Review the actual publication candidate and do not share scan output that contains private metadata.

## Current CI and Actions-log refresh (2026-12-30)

- **Candidate:** ticket branch `docs/12-third-party-notices` at `4833641` (the repository remains private). Push run [52761975489](https://github.com/majedsiefalnasr/dukkana/actions/runs/52761975489) completed the `secret-scan` job successfully. The workflow fetched full history and ran Gitleaks 8.30.1 across all available local refs with separate merge-parent diffs, then scanned the working tree; no match was reported.
- **Available Actions logs:** `gh run list --limit 100` returned 49 runs, all completed, from `2026-12-29T19:46:07Z` through `2026-12-30T13:41:04Z`. Compared with the three historical runs below, 46 newer runs completed: 14 Desktop and 32 Secret safety. All 118 completed job logs were downloaded without errors and scanned with Gitleaks 8.30.1 (`gitleaks dir --redact=100 --no-banner`): exit 0, zero matches. The verified `gitleaks_8.30.1_darwin_arm64.tar.gz` release asset SHA-256 was `b40ab0ae55c505963e365f271a8d3846efbc170aa17f2607f13df610a9aeb6a5`, matching the official v8.30.1 checksum manifest.
- **Limits:** This covered the 49 runs returned at that snapshot, bounded by the 100-run query. It cannot cover logs that GitHub has deleted or expired, inaccessible refs, or future runs. Repeat the review against a fresh publication candidate before a visibility decision. Gitleaks results do not prove the absence of all sensitive information; review artifacts and non-text content separately.

- **Flaky Windows E2E (open):** On candidate `046ee6d`, run [52764282022](https://github.com/majedsiefalnasr/dukkana/actions/runs/52764282022) job `163312607636` (`Native E2E (windows-2025)`) failed with `No window could be found when running "http://127.0.0.1:<port>/session" with method "POST"` at `scripts/desktop-e2e.mjs:63`, before any UI check. The same error appeared on run `52748807107`. One rerun of the failed jobs (job `163320094714`) passed in 9m38s, and all other checks on that run passed. The root cause is unconfirmed, so treat this as intermittent until it recurs. If it recurs, investigate window and WebDriver startup in `src-tauri/src/main.rs` and `scripts/desktop-e2e.mjs`.

## Historical Actions log review (2026-12-29)

The run list was refreshed on the review date. All three listed runs had completed by the final retrieval. The six job logs were downloaded to a separate local temporary directory using `gh run view --job ... --log` or the Actions job-log API. The review covered 2,764 log lines:

| Run | Job and conclusion | Lines |
| --- | --- | ---: |
| [52599744965](https://github.com/majedsiefalnasr/dukkana/actions/runs/52599744965) (#16 push) | `162762246362` secret-scan, success | 170 |
| [52599876810](https://github.com/majedsiefalnasr/dukkana/actions/runs/52599876810) (#16 PR) | `162762708075` secret-scan, success | 183 |
| [52599863238](https://github.com/majedsiefalnasr/dukkana/actions/runs/52599863238) (#15 PR) | `162762658616` macOS universal build, success | 1,122 |
| Same desktop run | `162762658948` Windows x64 build and smoke, success | 1,009 |
| Same desktop run | `162763902882` macOS x86_64 smoke, failure | 140 |
| Same desktop run | `162763902997` macOS arm64 smoke, failure | 140 |

Gitleaks 8.30.1 (`gitleaks dir --redact=100 --no-banner`) scanned the downloaded logs and exited 0. Additional keyword checks for credential values, private-key headers, customer data, national IDs and local filesystem paths found masked runner credentials, authentication configuration, scanner/test context and CI runner paths. No candidate literal credential values, customer-data/national-ID keyword matches or non-runner local paths were found by these checks. Raw log lines and private metadata are omitted from this report.

The desktop run listed two unexpired artifacts (`macos-universal` and `windows-x64`); neither secret-safety run listed artifacts. Artifact contents have not been examined in this review and remain a publication follow-up. The desktop run failed its two macOS smoke jobs, so these records do not establish a passing desktop CI result. Fresh runs and any new artifacts must be reviewed after integration.

## Dependency license follow-up (publication blocker)

The compatibility basis is [ADR 0003](adr/0003-license-and-service-boundary.md) and [M0 technical research, section 6](research/m0-technical-foundation.md#6-agpl-30). The final review must:

1. Inventory direct and transitive npm packages from the resolved pnpm lockfile and Rust crates from Cargo.lock, including platform-specific dependencies. Distinguish shipped components from developer/build-only tools. Use an npm license inventory tool and `cargo-deny` or an equivalent crate-license checker; inspect license files, not merely package metadata.
2. Inventory copied shadcn/ui components, fonts, icons, images, generated assets and other non-package material. Record their source, exact version or revision, license and required notices.
3. Check every license against AGPL-3.0-only compatibility, distinguishing dual-license alternatives from combined obligations. Retain copyrights and required third-party license/NOTICE files, and flag unknown, missing or incompatible terms for replacement or owner review. The research specifically identifies GPL-3.0, Apache-2.0, MPL-2.0 and OFL considerations; confirm permissive-license terms (MIT, BSD, ISC) against authoritative texts as well.
4. Verify release binaries have matching corresponding source and build/install scripts, and that interactive legal notices are present where applicable. Before modified network-accessible functionality is introduced, verify applicable section 13 source-offer requirements.

Record results and any remediation in this review or its linked evidence before authorizing visibility. A package scanner is not a legal opinion; unresolved compatibility, disclosure or privacy issues require owner review. No repository visibility, settings or branch protection was changed by #12.
