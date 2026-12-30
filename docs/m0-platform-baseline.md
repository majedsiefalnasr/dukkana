# M0 platform baseline — evidence and remaining checks

Date: 2026-12-30. Scope: [#13](https://github.com/majedsiefalnasr/dukkana/issues/13), under [#7](https://github.com/majedsiefalnasr/dukkana/issues/7). Source decisions: [ADR 0002](adr/0002-ui-stack-react-tauri.md), [ADR 0004](adr/0004-m0-ci-and-measurement.md), [M0 research](research/m0-technical-foundation.md), [PLAN](PLAN.md) and the [measurement contract](measurement-contract.md). This record is evidence, not an assertion that M0 is accepted.

## Automated evidence (completed)

The [desktop workflow run 52673016221](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221) succeeded for `d1fa037a570efd9dbbb1de66b07baf666e72c565` (#11), the same source tree as the integration merge `45c2995`. The run included Windows x64 build/smoke, macOS universal build, native smoke on both macOS architectures, and separate native E2E builds for Windows and both macOS architectures. Downloaded measurement reports and checked the job logs. The original artifacts have limited retention; the following is an aggregate record, not a copy of the raw reports or logs.

| Release report artifact | Runner / running binary | OS reported | Spawn to readiness (ms) | Memory at 30 s idle | Callback intervals ≤20 ms / max (ms) / target |
|---|---|---|---:|---|---|
| `windows-x64` | Windows Server 2025 hosted x64 / x86_64 | Windows Server 2025 (10.0.26100) | 850.96 | 69,701,632 bytes private working set, 6 processes | 100% / 17.5 / met |
| `macos-arm64-measurement` | macos-15 / aarch64 | 15.8.3 | 361.46 | Unavailable, 30,006 ms idle | 90.91% / 32 / not met |
| `macos-x86_64-measurement` | macos-15-intel / x86_64 | 15.8.3 | 975.71 | Unavailable, 30,042 ms idle | 0% / 100 / not met |

All three reports: version 0.1.0, release profile, one launch, `process_spawn`, first-after-boot and ten-launch average both `not_measured`, idle requirement met, `reduceMotion: true`, visible throughout, zero discarded intervals. Windows idle was 30,000 ms. The measurements describe hosted runner conditions, not the reference shop device or an owner's desktop. Readiness includes synthetic input, not physical input. The motion values are callback intervals, not displayed-frame times; the missed macOS targets warrant inspection, not a conclusion that visible jank occurred. The native reduced preference was true on all runners; these smoke measurements are not normal-motion visual validation.

Native E2E log evidence from the same run (test builds, not shipped binaries):

| Job | Simulated reduced=true (samples / maximum active animations) | Simulated reduced=false | Native preference=true |
|---|---:|---:|---:|
| [Windows](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221/job/163008583056) | 28 / 0 | 28 / 2 | 28 / 0 |
| [macOS Intel](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221/job/163008583073) | 15 / 0 | 15 / 2 | 14 / 0 |
| [macOS ARM](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221/job/163008583265) | 26 / 0 | 26 / 2 | 26 / 0 |

All three logs report passing native locale, mirroring, persistence, corrupt store and digits checks, and native motion preference checks. All report passing simulated offline shell and restart with native external CONNECT rejected by a loopback proxy. This is useful WebKit/WebView2 runtime evidence, but no physical network disconnection, actual OS preference toggle or by-eye observation was recorded. The native preference observed in CI was reduced=true only. No screenshots, proxy simulation or DOM samples substitute for an owner's visual review.

## Available Mac (partial timing evidence)

- Physical development Mac, model Mac15,6, Apple M3 Pro, 11 CPU cores, 18 GiB RAM; arm64, macOS 27.3 (26C62). The console had a logged-in user, WindowServer and a GUI bootstrap, but these checks alone do not establish an unlocked/visible app window.
- Source `45c2995`, app 0.1.0; built locally with `pnpm install --offline --frozen-lockfile` and `pnpm tauri build --bundles app` using the installed stable arm64 Rust toolchain. Build succeeded; executable was Mach-O arm64, SHA-256 `c6450a947eb908a0325a447f03344c3c89328fd44bde5ccf0489fb156f0cba0f` (identifies this build only).
- Attempted the contract runner: `node scripts/run-measure.mjs src-tauri/target/release/bundle/macos/Dukkana.app/Contents/MacOS/dukkana --out <temporary-report>`. It exited 1 before readiness: `No animation frame arrived within one second (readiness; visibility=hidden; focus=false)`. After the owner confirmed the screen was unlocked, read-only GUI checks reported a logged-in session and Safari in the foreground (the screen-lock field was unreported). Retried using the same executable with `--launches 10` and default 30-second idle; the first launch exited 1 with the identical hidden/unfocused WebView error, and an on-screen-window query showed no Dukkana window. No valid startup, memory or motion report from either attempt; do not treat failures as timing samples. Zero of ten launches completed. No first-after-boot attempt was made, and no reboot was performed. On the 2026-12-30 resume check, no Dukkana process was present, so no further launch was attempted: opening it would change the current UI state, and no visible/focused window could be verified without doing so. No current-run measurements or machine metadata were collected.
- The owner later ran `--launches 10` with the default idle period. The terminal showed `Ready 1145 ms after process start` for launch one. The runner printed that rounded time only after a successful exit and report validation. It then deleted the temporary JSON before launch two, which timed out at readiness with `visibility=hidden; focus=false`. The old runner wrote the result only at the end of the batch. This leaves one console timing, no recoverable report for that launch and no ten-launch average. A separate attempt had stopped during idle after eight completions. Keep these attempts separate.
- Physical footprint remains unavailable. The measurement contract records the earlier attribution investigation on macOS 27.3: WebKit GPU, WebContent and Networking helpers were parented by PID 1, so `footprint --targetChildren` omitted them; PID-difference attribution can count unrelated WebViews. No reliable attribution or fresh manual footprint figure was established in this attempt. Neither app-only memory nor CI Windows private working set substitutes for it.

For the alpha validation gate, run `node scripts/run-measure.mjs <bundle executable> --launches 10 --out <temporary-report>` with the default 30-second idle while the screen is unlocked and the app window stays visible. If interrupted, resume the same output with `--resume` only on the same machine and boot; the runner cannot verify that continuity, so it is an operator attestation. Only ten consecutive launches in one uninterrupted batch qualify for the average. Use a new output path for a fresh batch. Use `--first-after-boot` only when the owner confirms this is the first app launch since an actual boot. Keep raw reports outside the repository and add only the aggregate plus limitations here. Any quiet-machine external footprint sample must follow the attribution instructions in the contract and be labeled manual, not measured.

## Windows / visual and minimum-platform checks (remaining)

Parallels CLI exists locally. The initial read-only inventory failed to initialize in unattended mode (exit 7). After the owner reported Windows available, `prlctl list -a` succeeded: VM `Windows 11` was already running. The name is not verification of guest OS release, architecture or actual app execution. On the 2026-12-30 resume check, read-only `prlctl list -a` reported UUID `{c63e727a-ce01-4bde-b6ff-010ad58ddb84}` (`Windows 11`) as `paused`; the earlier running state recorded above is historical. No VM was started or stopped and no initialization/security/network/preferences were changed. An Apple Silicon Windows ARM guest may support a visual review, but even if it runs the x64 app by emulation, it is not x64 performance evidence.

| Check | Status / next evidence |
|---|---|
| macOS WebKit shell and motion by eye | Not performed; owner to inspect built release, Arabic RTL and English LTR, navigation and transition in normal/reduced motion. |
| Windows WebView2 shell and motion by eye in Parallels | Not performed; owner to provide available interactive guest and inspect equivalent shell and transition. |
| Native offline and OS reduced-motion behavior on both platforms | Native E2E simulations and observed preference are recorded above; actual disconnect/reconnect, preference changes and visible behavior still need owner-authorized interactive checks. |
| Windows 10 22H2 minimum OS runtime | Unavailable; no suitable verified device. Windows CI build 26100 is not Windows 10 22H2. |
| macOS 13.3 minimum OS runtime | Unavailable; local 27.3 and CI 15.8.3 do not exercise it. |
| Local Mac startup, including ten consecutive launches and first after boot | Blocked by hidden WebView; retry as described above. |
| Local Mac memory | Unavailable; reliable helper attribution unresolved. |
| Core i3 x64 Shop Computer (4–8 GB RAM) | Not tested; require real x64 reference hardware before M3/M4, per ADR 0002/0004. Neither this Mac nor a Windows ARM VM qualifies. |

The startup (<2 s), motion and provisional memory targets are not CI gates or transferable between these platforms. Windows private working set and macOS physical footprint differ; do not compare their numbers. The default WebView2 bootstrapper's offline-installation decision remains separate from offline shell runtime.

## Scope decision and alpha verification gate

On 2026-12-30, the owner chose to use GitHub CI evidence to complete M0 and defer hands-on device checks until alpha validation. This changes when the checks are required, not what they must establish. CI simulations remain labeled as simulations; no unavailable or unperformed check is marked passed.

Before an alpha is considered validated, record hands-on checks with multiple testers on representative Windows and macOS devices: WebView2 and WebKit visual review including motion by eye; Windows 10 22H2 and macOS 13.3 minimum-version checks where devices exist; real offline startup/reconnect; and actual OS reduced-motion behavior on both platforms. Record the device, OS, architecture, build, tester, steps and result for each check. Complete the real Mac baseline, including first launch after boot, ten consecutive launches, and the physical-footprint attribution result or explicit unavailable/manual status. Measure a real Core i3 x64 shop computer before M3 or M4. A Windows ARM VM is visual evidence only, not x64 performance evidence.

## Close-out gates

The automated #11 evidence and this report satisfy M0's evidence-recording scope once the agreed issue updates are approved. The Mac ten-launch/first-after-boot baseline, visual review, actual native settings/offline checks and minimum-OS checks remain unverified and are tracked as alpha validation gates above. #13 remains blocked by #12 until the owner resolves or explicitly re-scopes its open acceptance criteria; the WebView2 static-library source question and third-party notices must be resolved before distributing an alpha binary, and the private vulnerability-reporting route must be verified before making the repository public. This document neither changes those decisions nor authorizes distribution or publication.
