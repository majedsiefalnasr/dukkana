# M0 technical foundation: research notes

- **Purpose:** input for `/to-spec` on M0 (issue #5). This is research, not a decision record.
- **Retrieved:** all links were read on **2026-12-29**, from primary sources only (vendor docs, specifications, upstream source).
- **Tauri docs:** `v2.tauri.app` could not be reached from the research machine. Those pages were read from their [official source, branch `v2`](https://github.com/tauri-apps/tauri-docs/tree/v2/src/content/docs); the links point to the published site and were not opened.
- **Labels:** "Inference" marks a conclusion drawn from the sources. "Local check" marks something observed on one development Mac (Darwin 27.3). Nothing here was tested in a Tauri build.
- **Baseline:** [ADR 0002](../adr/0002-ui-stack-react-tauri.md), [ADR 0003](../adr/0003-license-and-service-boundary.md), [ADR 0004](../adr/0004-desktop-ci-and-measurement.md).

## Summary

| Area             | Finding                                                                                                  | Effect on the spec                                        |
| ---------------- | -------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| Targets          | Windows x64 and universal macOS are both supported                                                       | Set the macOS minimum explicitly; the default is 10.13    |
| OS floor         | Standard GitHub runners offer neither macOS 13 nor Windows 10                                            | CI cannot prove either minimum version                    |
| CI cost          | Private runs use a paid allowance; standard runners are free for public repositories                     | macOS costs about six times as much per minute as Windows |
| End-to-end tests | WebdriverIO with its embedded server covers both platforms                                               | The driver belongs in a test build, never the shipped one |
| Language         | One plugin call returns the OS language                                                                  | Small, well supported                                     |
| Measurement      | Startup is feasible; macOS memory and true frame times are not straightforward                           | Needs a short spike before the spec promises numbers      |
| AGPL-3.0         | Binaries need matching source; LAN use probably triggers section 13                                      | Add a source link and a dependency gate                   |
| gitleaks         | The official hook is pre-commit, not pre-push; the official Action skips some commits in our merge style | Use the pinned CLI in both places                         |

## 1. Build targets

**Windows x64**

- Tauri [officially supports only the MSVC Windows target](https://v2.tauri.app/distribute/windows-installer/). Use `x86_64-pc-windows-msvc`.
- The installer [downloads the WebView2 bootstrapper by default](https://v2.tauri.app/distribute/windows-installer/#webview2-installation-options) when the runtime is missing, which needs internet. `offlineInstaller` does not, and adds about 127 MB.
- Tauri says the runtime ships with Windows 10 (April 2018 or later) and Windows 11. Microsoft warns that [some devices might not have it](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution).
- Windows 10 [reached end of support on 2025-10-14](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro). Edge and WebView2 updates continue on Windows 10 22H2 [until at least October 2028](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-supported-operating-systems), without requiring the ESU program.

**macOS universal**

- `universal-apple-darwin` is a Tauri CLI target. It [needs both `aarch64-apple-darwin` and `x86_64-apple-darwin` installed](https://github.com/tauri-apps/tauri/blob/tauri-v2.13.1/crates/tauri-cli/src/build.rs).
- The [default minimum is macOS 10.13](https://v2.tauri.app/distribute/macos-application-bundle/). Set `bundle.macOS.minimumSystemVersion` to `13.3`.
- That value sets `LSMinimumSystemVersion` and `MACOSX_DEPLOYMENT_TARGET`, and is [ignored in `tauri dev`](https://github.com/tauri-apps/tauri/blob/tauri-v2.13.1/crates/tauri-utils/src/config.rs). Check it on a built bundle.
- Tailwind CSS v4 [depends on Safari 16.4 or later](https://tailwindcss.com/docs/compatibility), which is a plausible reason for the 13.3 floor. Apple lists [Safari 16.4 for Big Sur, Monterey and Ventura](https://developer.apple.com/documentation/safari-release-notes/safari-16_4-release-notes). No source read here ties that WebKit version to macOS 13.3 exactly.

**Versions:** the latest stable Tauri is [2.13.1](https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.13.1) (2026-12-12). Version 3 is in alpha; stay on 2.x.

## 2. GitHub Actions: runners, cost, visibility

**Runners** ([reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners))

| Need                | Label                              | Private repository spec |
| ------------------- | ---------------------------------- | ----------------------- |
| Windows x64         | `windows-2022`, `windows-2025`     | 2 CPU, 8 GB             |
| macOS Apple Silicon | `macos-15`, `macos-26`             | 3 CPU (M1), 7 GB        |
| macOS Intel         | `macos-15-intel`, `macos-26-intel` | 4 CPU, 14 GB            |

- Pin a versioned label rather than `-latest`. GitHub [starts retiring the oldest image](https://github.com/actions/runner-images#image-deprecation-policy) once a new OS version is released.
- The x64 Windows images are Windows Server. The Windows 11 images are Arm64.
- Inference: one macOS runner can build the universal app, but smoke-testing both halves natively needs an Intel job and an Apple Silicon job.

**Cost while private**

- GitHub Free includes [$12 of compute per month and 500 MB of artifact storage](https://docs.github.com/en/billing/concepts/product-billing/github-actions). GitHub Pro includes $18 and 1 GB.
- Rates are [$0.010 per minute for Windows and $0.062 for macOS](https://docs.github.com/en/billing/reference/actions-runner-pricing). Each job rounds up to a whole minute.
- Illustration with assumed durations: 10 Windows minutes plus 15 macOS minutes cost $1.03, so $12 covers about 11 runs a month.
- [`retention-days: 7`](https://github.com/actions/upload-artifact#retention-period) replaces the 90-day default. Expiry stops future storage charges; [storage already accrued stays on the bill](https://docs.github.com/en/billing/concepts/product-billing/github-actions).

**If the repository becomes public**

- Standard runners become [free](https://docs.github.com/en/billing/concepts/product-billing/github-actions). Larger runners stay billed.
- [Code, Actions history and logs become visible to everyone, and anyone can fork](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/setting-repository-visibility). Review old logs as well as Git history first.
- [Protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches) and [rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets) work on public repositories with GitHub Free. Private repositories need Pro or higher, so on Free the "never commit to `develop`" rule is convention only.
- GitHub [secret scanning](https://docs.github.com/en/code-security/concepts/secret-security/secret-scanning) is free for public repositories. For user-owned private repositories it requires an Enterprise setup.

## 3. Desktop end-to-end testing

**Recommended:** [WebdriverIO with `@wdio/tauri-service`](https://v2.tauri.app/develop/tests/webdriver/), which the Tauri docs name as the recommended route on Windows, Linux and macOS.

| Route                     | Windows | macOS | Note                                                                                     |
| ------------------------- | ------- | ----- | ---------------------------------------------------------------------------------------- |
| Embedded server (default) | Yes     | Yes   | Runs inside the app; no external driver                                                  |
| `tauri-driver` directly   | Yes     | No    | [No WKWebView driver exists](https://v2.tauri.app/develop/tests/webdriver/manual-setup/) |
| CrabNebula                | Yes     | Yes   | Paid API key required for macOS                                                          |

- The driver plugin exposes automation over HTTP and must [never be registered in production builds](https://github.com/webdriverio/desktop-mobile/blob/main/packages/tauri-plugin-webdriver/README.md). Upstream shows two ways to exclude it: `debug_assertions` or a Cargo feature.
- In a build that registers it, the server binds to `127.0.0.1` and [starts only when `TAURI_WEBDRIVER_PORT` is set](https://github.com/webdriverio/desktop-mobile/blob/main/packages/tauri-service/docs/plugin-setup.md).
- The service reached [v2.0.0 on 2026-12-19](https://github.com/webdriverio/desktop-mobile/releases), ten days before this research. Pin exact versions. Its [known issues](https://github.com/webdriverio/desktop-mobile/blob/main/packages/tauri-service/docs/release-notes/v2.0.0.md) concern frames, which the M0 shell does not need.

**Suggested split (inference):**

1. **Smoke check on the real release artifact:** launch it, wait for a ready signal, exit cleanly. No WebDriver.
2. **UI tests on a separate test build:** a Cargo feature adds the driver. Cover RTL layout, language switching and persistence.

A green UI test therefore does not prove that the shipped binary works; the smoke check covers that.

## 4. First-launch language and saved choice

- Use the official [OS information plugin](https://v2.tauri.app/plugin/os-info/). `locale()` returns a BCP-47 tag, or [nothing if it cannot be read](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/os/src/lib.rs).
- It delegates to the `sys-locale` crate, which reads the user's **preferred language list**:
  - macOS: [`CFLocaleCopyPreferredLanguages`](<https://developer.apple.com/documentation/corefoundation/cflocalecopypreferredlanguages()>)
  - Windows: [`GetUserPreferredUILanguages`](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getuserpreferreduilanguages)
- Inference: this suits the rule "English device gets English, everything else gets Arabic", because it follows display language rather than regional format. Compare the primary subtag (`en`), not the full tag (`en-US`). A missing value falls to Arabic.
- Save the choice with the official [store plugin](https://v2.tauri.app/plugin/store/). It writes to the [app data directory](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/store/src/store.rs), auto-saves after 100 ms by default, and saves on graceful exit. Call `save()` straight after an explicit choice so that a crash cannot lose it.
- Save only explicit choices. Otherwise a detected default looks like a user decision, and later OS language changes are ignored.

## 5. Performance measurement

No official source read here describes a single cross-platform method. The three metrics differ greatly in difficulty.

### Startup: feasible

- Windows gives the process creation time through [`GetProcessTimes`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes).
- For one method on both platforms, have a small launcher record the time, start the app, and stop at a "ready" signal (inference).
- Do not use the web page's clock alone. [`performance.timeOrigin`](https://www.w3.org/TR/hr-time-3/) belongs to the page, so it misses the native startup before it.
- Microsoft notes that a [cold launch must start WebView2 processes and disk caches](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance). Report the first launch separately from the ten-launch average.
- "First launch after boot" needs a controlled reboot. Hosted CI cannot provide a comparable figure (inference).

### Memory: feasible on Windows, unresolved on macOS

**Windows**

- [`GetProcessInfos`](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2environment8) lists the processes sharing the app's user data folder, except crashpad. Tauri [exposes the WebView2 environment](https://github.com/tauri-apps/tauri/blob/tauri-v2.13.1/crates/tauri/src/webview/mod.rs) needed to call it.
- Add the app's own process and sum the results. Take the list at sampling time, because [the process count changes](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model).
- `PrivateWorkingSetSize` needs [Windows 10 22H2 or Windows 11 22H2 with the September 2023 update](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2).

**macOS**

- WebKit's process IDs and footprints are exposed only through private headers ([`WKWebViewPrivate.h`](https://github.com/WebKit/WebKit/blob/main/Source/WebKit/UIProcess/API/Cocoa/WKWebViewPrivate.h), [`WKProcessPoolPrivate.h`](https://github.com/WebKit/WebKit/blob/main/Source/WebKit/UIProcess/API/Cocoa/WKProcessPoolPrivate.h)). Apple's [`libproc.h`](https://github.com/apple-oss-distributions/xnu/blob/main/libsyscall/wrappers/libproc/libproc.h) also describes its interfaces as private and subject to change. Keep both out of the shipped app.
- Apple's `footprint` tool (`man footprint`) reports a de-duplicated total for several processes and can write JSON.
- Local check: WebKit helper processes have parent PID 1, not the app. `footprint --targetChildren` should therefore miss them.
- Candidate for a spike: on a quiet Mac, compare WebKit PIDs before and after launch, then pass the new ones and the app to `footprint`. This runs outside the app and can misattribute helpers if another WebKit app starts.

The two platforms report different quantities. Do not compare them directly or assume that 200 MB means the same on both.

### Motion: approximate in the app, accurate only with OS tracing

- `requestAnimationFrame` follows the browser's [rendering opportunities](https://html.spec.whatwg.org/multipage/webappapis.html#rendering-opportunity), which depend on refresh rate, page performance and visibility. The browser may deliberately drop to a steady 30 per second.
- Its intervals are a useful jank signal, not proof of what reached the screen (inference). Label the JSON field "callback interval", not "frame time".
- Record refresh rate, visibility and power state. The 20 ms target assumes a display of at least 60 Hz.
- For real traces, Windows has the [`WebView2.wprp` profile for Windows Performance Recorder](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance). On macOS, `xcrun xctrace` includes an "Animation Hitches" template (local check). Whether it captures WKWebView content usefully is untested.

### Consequence for `--measure`

ADR 0004 has the release build write all metrics as JSON. Startup, callback intervals and Windows memory can fit that design. macOS memory probably needs an external script that merges its result into the same file.

## 6. AGPL-3.0

This is a reading of the licence, not legal advice. Source: [AGPL-3.0 text](https://www.gnu.org/licenses/agpl-3.0.txt).

**When distributing the desktop app**

- **Section 6:** provide the complete Corresponding Source for each binary. With downloads, offer it at no further charge, with clear directions next to the binary, for as long as needed.
- **Section 1:** that source includes the scripts that control building and installing. Tag each release so that binary and source match.
- **Section 5:** modified versions carry change notices and license the whole work under AGPL. Interactive interfaces display Appropriate Legal Notices.

**When used over a network**

- **Section 13:** a modified version must prominently offer its source, free, to everyone interacting with it remotely.
- The FSF says this covers programs [expressly designed to accept user requests and respond over a network](https://www.gnu.org/licenses/gpl-faq.html#AGPLv3InteractingRemotely). Whether it is called a client or a server [does not matter](https://www.gnu.org/licenses/gpl-faq.html#AGPLv3ServerAsUser).
- Inference: the planned local-network mode is likely covered, not just a future cloud service. An "About / Source code" entry in M0 is cheap and prepares for this.
- Section 6 allows charging for copies, so paid hosting is compatible in principle. Access to the required source cannot be paid.

**Compatibility gate for dependencies**

| Licence                | Position                                                                                        | Source                                                                        |
| ---------------------- | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| GPL-3.0                | May be combined; each part keeps its own licence                                                | AGPL section 13, [FSF FAQ](https://www.gnu.org/licenses/gpl-faq.html#AGPLGPL) |
| Apache-2.0             | May be included in GPLv3 projects, not the reverse. Applying this to AGPL-3.0 is an inference   | [Apache](https://www.apache.org/licenses/GPL-compatibility.html)              |
| MPL-2.0                | Names AGPL-3.0 as a Secondary License; check for "Incompatible With Secondary Licenses" notices | [MPL 2.0](https://www.mozilla.org/media/MPL/2.0/index.txt)                    |
| OFL (fonts)            | Bundling with software is allowed; keep the notices                                             | [OFL FAQ](https://openfontlicense.org/ofl-faq/)                               |
| Anything else, or none | Stop and review                                                                                 | Owner decision                                                                |

- The FSF licence list could not be retrieved (timeouts), so MIT, BSD and ISC are not cited here. Confirm them when writing the allowlist.
- Cover Rust crates, npm packages, copied UI components, fonts, icons and images.
- [`cargo-deny`](https://embarkstudios.github.io/cargo-deny/checks/licenses/index.html) can check crate licences against a list. npm needs a separate tool. Neither gives a legal verdict.

## 7. gitleaks

**Status**

- The latest release is [v8.30.1](https://github.com/gitleaks/gitleaks/releases/tag/v8.30.1) (2026-03-21), MIT licensed, with macOS, Windows and Linux binaries and a checksums file.
- The author calls it [feature complete, with security patches only](https://github.com/gitleaks/gitleaks#readme), and is moving to [Betterleaks](https://github.com/betterleaks/betterleaks). It remains usable for M0; revisit later.

**Pre-push**

- Upstream ships [pre-commit hooks only](https://github.com/gitleaks/gitleaks/blob/v8.30.1/.pre-commit-hooks.yaml). They scan staged changes, so they do not meet a pre-push requirement as they stand.
- Git's [`pre-push` hook](https://git-scm.com/docs/githooks#_pre_push) receives the refs on standard input, and a non-zero exit stops the push. gitleaks [exits with 1 on a leak and accepts a commit range](https://github.com/gitleaks/gitleaks#readme) through `--log-opts`.
- A small project script must join the two:
  - Existing branch: scan `<remote>..<local>`.
  - New branch (remote ID all zeroes): scan commits not yet on the remote.
  - Deleted branch (local ID all zeroes): skip.
- Do not copy the README's `--all A..B` example for this. `--all` adds every ref, so the scan is no longer limited to the push (inference).
- A local hook can be bypassed or never installed. CI is the real gate.

**CI: prefer the CLI over the official Action**

- The [Action v3](https://github.com/gitleaks/gitleaks-action) defaults to [gitleaks 8.24.3](https://github.com/gitleaks/gitleaks-action/blob/v3.0.0/src/index.js) unless `GITLEAKS_VERSION` is set.
- On pushes and pull requests it scans with [`--no-merges --first-parent`](https://github.com/gitleaks/gitleaks-action/blob/v3.0.0/src/gitleaks.js). Inference: because this project uses merge commits, an integration PR would skip commits that arrived through ticket PRs.
- It has its own [end-user licence](https://github.com/gitleaks/gitleaks-action/blob/v3.0.0/LICENSE.txt). Organization-owned repositories need a key; personal accounts do not.

**Suggested setup**

- Pin v8.30.1 in both places and verify the download against the release checksums.
- Check out with `fetch-depth: 0` and run `gitleaks git --redact` without `--log-opts`. That mode scans [full history across all refs](https://github.com/gitleaks/gitleaks/blob/v8.30.1/sources/git.go).
- Add `gitleaks dir` for the current files. Git [shows no diff for merge commits by default](https://git-scm.com/docs/git-log#_diff_formatting), so a secret added while resolving a merge could be missed.
- Before going public, run a full scan on a fresh mirror clone and review Actions logs separately.

## Decisions still needed (historical pre-spec snapshot)

Most questions below were subsequently resolved in [#5](https://github.com/majedsiefalnasr/dukkana/issues/5), [#7](https://github.com/majedsiefalnasr/dukkana/issues/7), [ADR 0004](../adr/0004-desktop-ci-and-measurement.md), and the 2026-12-30 public-repository release.

**Owner**

| #   | Question                                                                                 | Recommendation                                                                                           |
| --- | ---------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| 1   | Keep Windows 10, which is past end of support?                                           | Yes, limited to 22H2: WebView2 updates continue and the memory metric needs it                           |
| 2   | Small Windows installer that may need internet, or about 127 MB more that works offline? | Decide before shops install it; the default is enough for M0                                             |
| 3   | What happens when the private CI allowance runs out?                                     | Set a budget; run macOS on PRs into `develop` and on demand. This narrows ADR 0004, so it needs approval |
| 4   | When does the repository become public?                                                  | After the history, log and licence reviews                                                               |
| 5   | How will contributions be licensed?                                                      | Decide before accepting the first outside contribution                                                   |

**Spec**

| #   | Question                                               | Recommendation                                                                     |
| --- | ------------------------------------------------------ | ---------------------------------------------------------------------------------- |
| 6   | What exactly is "interactive"?                         | Sidebar rendered, fonts loaded, language applied, first input accepted             |
| 7   | Which memory quantity applies on each OS?              | Private working set on Windows, physical footprint on macOS, with separate targets |
| 8   | Can macOS helper processes be attributed reliably?     | Time-boxed spike; otherwise report macOS memory as manual                          |
| 9   | Is callback interval enough for the motion target?     | Yes for M0 if labelled correctly; use OS tracing before M3 or M4                   |
| 10  | How are the minimum OS versions verified?              | Manual check on macOS 13.3 and Windows 10 22H2; CI cannot do it                    |
| 11  | Which smoke checks run on Intel and Apple Silicon?     | Launch the same universal artifact on both                                         |
| 12  | What if the saved language file is missing or damaged? | Fall back to detection and do not block startup                                    |
