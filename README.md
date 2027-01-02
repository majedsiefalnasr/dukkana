# Dukkana

Dukkana is an Arabic-first desktop application for shop computers. It aims to support local shop operations without subscription limits. M0 is a technical shell for Windows x64 and macOS (Intel and Apple Silicon); it does not yet implement business operations, storage of customer data, authentication or cloud services.

## Build and run the M0 shell

Once the M0 app bootstrap has been integrated, install Node.js, pnpm, Rust (stable), and the [Tauri 2 platform prerequisites](https://v2.tauri.app/start/prerequisites/). On Windows this includes the MSVC build tools and WebView2; on macOS, Xcode command-line tools. Follow any version requirements declared by the app's manifests.

From the repository root:

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
```

For a native release build, install pinned Go (`1.27.5`), provision the authenticated `age` resources into a fresh directory, build with the generated resource config, and verify the packaged bytes:

```sh
node scripts/bundle-age.mjs /path/to/new-age-bundle native
pnpm tauri build --config /path/to/new-age-bundle/tauri.age.conf.json
node scripts/bundle-age.mjs /path/to/new-age-bundle verify src-tauri/target/release/bundle/macos/Dukkana.app/Contents/Resources
```

On Windows, install the generated NSIS bundle (e.g. `src-tauri/target/release/bundle/nsis/*.exe`) and pass the installation directory to `bundle-age.mjs verify`. On macOS, install both Rust Apple targets, pass `universal` instead of `native` to `scripts/bundle-age.mjs`, and build with `pnpm tauri build --config /path/to/new-age-bundle/tauri.age.conf.json --target universal-apple-darwin --bundles app`. See [ADR 0004](docs/adr/0004-desktop-ci-and-measurement.md) for the M0 checks and build policy.

After the macOS universal build, verify the bundled helpers:

```sh
node scripts/bundle-age.mjs /path/to/new-age-bundle verify src-tauri/target/universal-apple-darwin/release/bundle/macos/Dukkana.app/Contents/Resources
```

## Desktop checks

The pull-request workflow runs WebdriverIO against a separate, feature-enabled native executable (Windows WebView2 and macOS WKWebView), not against a browser or the distributed application. It uses the embedded W3C driver directly. To reproduce on an interactive desktop (with a fresh `age` staging directory from `scripts/bundle-age.mjs`):

```sh
node scripts/bundle-age.mjs /path/to/new-age-bundle native
pnpm tauri build --features desktop-e2e --config src-tauri/tauri.e2e.conf.json --config /path/to/new-age-bundle/tauri.age.conf.json --bundles app
node scripts/bundle-age.mjs /path/to/new-age-bundle verify src-tauri/target/release/bundle/macos/Dukkana.app/Contents/Resources
node scripts/desktop-e2e.mjs src-tauri/target/release/bundle/macos/Dukkana.app/Contents/MacOS/dukkana
```

On Windows, build with `--bundles nsis`, install the generated `.exe` into a clean directory, verify that directory with `scripts/bundle-age.mjs ... verify`, and pass the installed `dukkana.exe` to `scripts/desktop-e2e.mjs`. The test build uses an isolated application identifier and refuses to overwrite an existing test preference directory. Do not distribute it: the embedded server listens on loopback when `TAURI_WEBDRIVER_PORT` is set. The regular release excludes the optional driver; CI checks the release dependency graph and scans the shipped executable for the pinned driver's environment and route markers, with the feature-enabled build as a positive control. A real `--measure` run must report release and native architecture labels, at least 30 seconds of idle, a nonempty motion sample while visible, and measured Windows private working set (macOS physical footprint is explicitly unavailable). Measurements are contract checks, not performance gates.

The suite checks Latin digits in both languages, the actual runner language and the webview's native reduced-motion media query. Each CI runner also launches the test executable with two independent simulations:

- Offline: a native WebView2 or WKWebView proxy on loopback rejects network requests without forwarding them. The shell must launch, load its bundled Cairo font, switch language, navigate and persist preferences across restart. An HTTPS navigation to a reserved `.invalid` domain must produce a CONNECT request rejected by the local proxy. This demonstrates the proxy path without changing the existing CSP. Local resources and IPC remain available; the simulation does not disable host network interfaces or establish that every possible native network API is blocked. The WKWebView proxy uses the macOS 14+ API on the macOS 15 CI runners.
- Reduced motion: the test executable injects a fixed `matchMedia` preference before the application runs, once for each value. The application's existing motion logic must produce the expected computed opacity, horizontal translation and active Web Animations across a real navigation change. Normal motion is a positive control; reduced motion must stay still. This simulates the JavaScript preference used by the transition, not the operating system or CSS media-query engine.

The simulations are compiled only with the `desktop-e2e` feature, and release binary checks look for their environment markers as well as the driver's markers. No host network settings or OS preferences are changed. A frame timeout reports the observation stage and webview visibility/focus; a locked desktop cannot establish successful motion observation.

For actual OS preference evidence, enable/disable the native reduced-motion setting on an interactive test desktop and set `DUKKANA_E2E_EXPECT_REDUCED_MOTION` to `true`/`false` before each run. For actual offline startup, disconnect external network interfaces (keep loopback available) and append `--offline` to the test command; it checks OS network interfaces before and after real launches and refuses to pass on a connected desktop. Actual network disconnect and both native motion settings on Windows and macOS remain evidence gaps for the M0 closing review (#13) until verified on suitable desktops.

The pinned test-only Rust plugin and WebdriverIO are outside the release dependency graph. The [third-party license evidence](docs/third-party-licenses/README.md) and [post-#8 npm inventory](docs/third-party-licenses/npm-post8-inventory.md) distinguish runtime, build and WebdriverIO-only packages and record metadata conflicts, embedded notices and unavailable package files. They are evidence for review, not a legal compatibility conclusion or permission to redistribute test tooling.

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
