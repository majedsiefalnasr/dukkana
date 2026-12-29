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

## Desktop checks

The pull-request workflow runs WebdriverIO against a separate, feature-enabled native executable (Windows WebView2 and macOS WKWebView), not against a browser or the distributed application. It uses the embedded W3C driver directly, without the additional mocking plugin. To reproduce on an interactive desktop:

```sh
pnpm tauri build --no-bundle --features desktop-e2e --config src-tauri/tauri.e2e.conf.json
node scripts/desktop-e2e.mjs src-tauri/target/release/dukkana
```

Use `dukkana.exe` on Windows. The test build uses an isolated application identifier and refuses to overwrite an existing test preference directory. Do not distribute it: the embedded server listens on loopback when `TAURI_WEBDRIVER_PORT` is set. The regular release excludes the optional driver; CI checks the release dependency graph and scans the shipped executable for the pinned driver's environment and route markers, with the feature-enabled build as a positive control. A real `--measure` run must report release and native architecture labels, at least 30 seconds of idle, a nonempty motion sample while visible, and measured Windows private working set (macOS physical footprint is explicitly unavailable). Measurements are contract checks, not performance gates.

The suite checks Latin digits in both languages and the actual runner language and webview's native reduced-motion media query. It captures computed opacity, horizontal translation and active Web Animations across a real navigation change, requiring visible motion in normal mode and none in reduced mode. It does not change OS settings or simulate them in JavaScript. A frame timeout reports the observation stage and webview visibility/focus. To verify both motion settings, enable/disable the native reduced-motion setting on an interactive test desktop and set `DUKKANA_E2E_EXPECT_REDUCED_MOTION` to `true`/`false` before each run. For offline startup, disconnect external network interfaces (keep loopback available) and append `--offline` to the test command; it checks OS network interfaces before and after real launches and refuses to pass on a connected desktop. Hosted CI does not yet prove disconnected startup or both native motion settings. A locked desktop is not equivalent to a successful native GUI run.

The pinned test-only Rust plugin and WebdriverIO are MIT-licensed. The `css-value@0.0.1` transitive npm package has no license metadata, but its installed `Readme.md` contains the MIT license. Other resolved test dependencies include permissive and existing compatible licenses; they are not part of the release feature set.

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
