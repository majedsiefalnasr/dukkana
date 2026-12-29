# Pre-publication repository safety review

Review date: 2026-12-29. Baseline: integration commit `7a729e9`, before M0 app bootstrap (#8) was integrated. This is evidence for the owner's separate visibility decision, not a decision to publish. The repository remains private.

| Area | Finding | Remaining action |
| --- | --- | --- |
| Remote Git history | A fresh mirror clone contained 10 refs and 18 unique commits. Gitleaks 8.30.1 scanned all refs, including separate merge-parent diffs; exit 0, no leaks found. All 13 unique historical file paths were Markdown documentation. | Repeat on a fresh mirror after integration, including all advertised refs. Review any findings privately, rotate exposed credentials, and remediate history before publication. |
| Local Git history and files | The baseline's branch, tag and remote refs contained 18 commits. The full-history scan and working-tree scan both exited 0. Local tool version and download digest were verified. | Repeat against the final publication candidate, including new files. Local tool checkpoint refs are not publication refs; do not publish them. |
| GitHub Actions | `gh run list --limit 100` returned zero available runs. There were no available logs to inspect; this is not a clearance for future logs. | After CI runs, review all available logs and downloadable artifacts, checking for credentials, customer data and private paths. Inspect relevant workflow configuration and remove unsafe logs/artifacts; rotate credentials if exposed. |
| Dependencies | The baseline contained documentation only: no npm or Cargo manifests/lockfiles, copied UI components or bundled assets. No app dependency inventory was available to assess. Gitleaks CLI and `actions/checkout` report MIT licenses; these are CI/developer tools, not components distributed within the app. | Complete the resolved dependency and asset review after #8 and all remaining M0 tickets are integrated. Do not publish based solely on this baseline. |
| Reporting | The repository was private and the private vulnerability reporting endpoint returned HTTP 404. The security policy documents the intended reporting form and existing private collaborator channel. | The owner must confirm a working private route and enable/verify GitHub private vulnerability reporting when available. |

Secret scan commands (use a separate temporary mirror, not the application working tree):

```sh
gitleaks git --redact=100 --no-banner --log-opts='--all --full-history --diff-merges=separate' /path/to/mirror.git
gitleaks dir --redact=100 --no-banner .
```

A clean scan means the scanner found no matching secrets. It cannot prove the absence of sensitive data, secrets outside its rules, binary customer documents, inaccessible refs, deleted logs or external copies. Review the actual publication candidate and do not share scan output that contains private metadata.

## Dependency license follow-up (publication blocker)

The compatibility basis is [ADR 0003](adr/0003-license-and-service-boundary.md) and [M0 technical research, section 6](research/m0-technical-foundation.md#6-agpl-30). The final review must:

1. Inventory direct and transitive npm packages from the resolved pnpm lockfile and Rust crates from Cargo.lock, including platform-specific dependencies. Distinguish shipped components from developer/build-only tools. Use an npm license inventory tool and `cargo-deny` or an equivalent crate-license checker; inspect license files, not merely package metadata.
2. Inventory copied shadcn/ui components, fonts, icons, images, generated assets and other non-package material. Record their source, exact version or revision, license and required notices.
3. Check every license against AGPL-3.0-only compatibility, distinguishing dual-license alternatives from combined obligations. Retain copyrights and required third-party license/NOTICE files, and flag unknown, missing or incompatible terms for replacement or owner review. The research specifically identifies GPL-3.0, Apache-2.0, MPL-2.0 and OFL considerations; confirm permissive-license terms (MIT, BSD, ISC) against authoritative texts as well.
4. Verify release binaries have matching corresponding source and build/install scripts, and that interactive legal notices are present where applicable. Before modified network-accessible functionality is introduced, verify applicable section 13 source-offer requirements.

Record results and any remediation in this review or its linked evidence before authorizing visibility. A package scanner is not a legal opinion; unresolved compatibility, disclosure or privacy issues require owner review. No repository visibility, settings or branch protection was changed by #12.
