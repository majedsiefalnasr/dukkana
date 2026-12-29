# Dukkana

Dukkana is an Arabic-first desktop application for shop computers. It aims to support local shop operations without subscription limits. M0 is a technical shell for Windows x64 and macOS (Intel and Apple Silicon); it does not yet implement business operations, storage of customer data, authentication or cloud services.

## Build and run the M0 shell

Once the M0 app bootstrap has been integrated, install Node.js, pnpm, Rust (stable), and the [Tauri 2 platform prerequisites](https://v2.tauri.app/start/prerequisites/). On Windows this includes the MSVC build tools and WebView2; on macOS, Xcode command-line tools. Follow any version requirements declared by the app's manifests.

From the repository root:

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
```

For a native release build use `pnpm tauri build`. On macOS, install both Rust Apple targets and use `pnpm tauri build --target universal-apple-darwin` for a universal build. See [ADR 0004](docs/adr/0004-m0-ci-and-measurement.md) for the M0 checks and build policy.

## Contributing safely

Follow [AGENTS.md](AGENTS.md) and the [Git workflow](docs/agents/git-flow.md). Never put real shop records, customer images, identity documents, local settings, keys or credentials in the repository, including test fixtures. Ignore rules are a backup, not a data-classification system. Use synthetic test data. External contribution licensing/CLA decisions are pending; do not assume external contributions are accepted yet.

Install the pinned [gitleaks v8.30.1 CLI](https://github.com/gitleaks/gitleaks/releases/tag/v8.30.1) for your operating system. Compare the downloaded archive's SHA-256 to the published release checksum before extracting it, then put the executable on `PATH`. Verify `gitleaks version` reports `8.30.1`. In Git Bash on Windows, or a terminal on macOS/Linux, run:

```sh
git config --local core.hooksPath .githooks
sh scripts/test-pre-push.sh
```

Check any existing hooks configuration first; this setting replaces it for this repository (and is shared with its worktrees). The hook scans outgoing commits, including merge changes. It conservatively scans all ancestors for new refs or when a remote commit is not available locally. It rejects a push on scan or scanner failure; deleting a ref does not scan commits. The test uses temporary local repositories and a synthetic credential, never a network push.

The hook can be bypassed or absent, so CI independently scans complete fetched history and the working tree. To reproduce locally:

```sh
gitleaks git --redact=100 --no-banner --log-opts='--all --full-history --diff-merges=separate' .
gitleaks dir --redact=100 --no-banner .
```

Do not paste unredacted findings into issues, logs or chats. See the [security policy](SECURITY.md) for private reporting and the [pre-publication review](docs/repository-safety-review.md) for remaining gates.

## License

Copyright (C) 2026 Dukkana contributors.

Dukkana is free software licensed under the GNU Affero General Public License, version 3 only (`AGPL-3.0-only`), without warranty, to the extent permitted by law. See [LICENSE](LICENSE) for the complete terms. Third-party components retain their respective licenses and notices. Distribution of binaries requires corresponding source, and applicable modified network-accessible versions must provide the source offer required by section 13. The license does not grant trademark rights. See [ADR 0003](docs/adr/0003-license-and-service-boundary.md).
