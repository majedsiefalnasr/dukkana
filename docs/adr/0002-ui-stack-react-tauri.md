# ADR 0002: UI and app stack: React + Tauri 2, Rust server

**Status:** Accepted initial direction (owner decision, 2026-12-29); implementation details remain provisional and are revisited in `/grill-with-docs` before each milestone. Supersedes the UI framework part of ADR 0001.

## Context

ADR 0001 compared Flutter (shadcn_flutter, forui) with a React prototype. The React prototype looked more finished, and the owner works mainly in React. Motion quality and performance are the owner's main concerns.

The prototype was built and checked on macOS only. Evidence and its limits are in ADR 0001. The prototype commits are on the deleted branch `feature/ui-prototype`; reference SHAs: `b19a588`, `3257eaa`, `7ab77d6`, `a05e8ae`, `284b0e1` (recoverable with `git reflog` or by SHA while Git still has the objects).

## Decision

1. **UI:** React + TypeScript + shadcn/ui + `motion`, inside **Tauri 2**. Replaces Flutter.
2. **Platforms, in order:** Windows x64 and macOS universal (Intel and Apple Silicon) at the same time, built in CI from day one. Then Android, then iOS later. Tauri 2 mobile is the first candidate for Android; Capacitor is not needed unless the Tauri 2 mobile prototype fails.
3. **Server:** written in Rust inside the Tauri backend. No separate runtime is shipped.
4. **Database and encryption (initial direction):** SQLite with AES-GCM for sensitive fields and Keychain (macOS) or DPAPI (Windows). The M1 grilling outcome replaces the provisional encryption direction with conditional SQLCipher adoption; see [ADR 0005](0005-encrypted-database.md).
5. **Performance acceptance (provisional):** reference device Core i3 with 4 to 8 GB RAM; startup under 2 seconds; 60 frames per second without jank; memory under 200 MB as a provisional goal. M0 establishes platform-specific metrics and baselines; do not compare Windows and macOS memory quantities directly. Measure on real x64 hardware for the reference-device decision. An Apple Silicon VM running Windows is ARM64 and is not a valid x64 performance target.
6. **Motion rules:** animate only `transform` and `opacity`; respect the OS "reduce motion" setting; check every motion on both WebView2 (Windows) and WebKit (macOS), since rendering differs.
7. **M0 scope:** technical skeleton only: a React + TypeScript + Tauri 2 root application; an RTL-capable shell with sidebar, title, content area, and one transition; OS-locale-based Arabic/English setup with persisted user choice; a release measurement mode that writes JSON; and CI for Windows x64 and universal macOS. CI smoke-checks the Windows build and runs the universal macOS app natively on Intel and Apple Silicon; retain build artifacts for seven days. UI tests use a separate test build with WebDriver support, excluded from shipped builds. M0 includes AGPL-3.0 licensing, repository basics, secret scanning before push and in CI, and security reporting. No cashier feature, subscriptions, database, or business-data storage. Android is validated in a short Tauri 2 mobile spike after M0, including build, runtime, and CI feasibility, before mobile features begin.
8. **Initial locale and identifier:** English OS locale selects English; all other locales select Arabic. A user selection is persisted and takes precedence on later launches. If the saved selection is missing or damaged, fall back to the OS locale and allow startup to continue. Use Latin digits in both locales. The application identifier is `io.github.majedsiefalnasr.dukkana`.
9. **Local and paid services:** local shop use and local-network features remain available without subscription limits. Cloud backup and multi-branch synchronization may be paid services. No subscription implementation is in M0; review licensing and data-protection implications before implementing cloud services.
10. **Performance measurement:** startup ends when the sidebar is rendered, fonts are loaded, language and direction are applied, and the first input is accepted; the tool records the first launch after boot and the average of 10 consecutive launches. Windows memory is private working set after 30 seconds idle. macOS memory is physical footprint measured by an external helper only if process attribution proves reliable; otherwise record it as unavailable/manual. These quantities are not directly comparable, and 200 MB remains a provisional goal pending per-platform budgets. Motion uses `requestAnimationFrame` callback intervals as a proxy, not displayed-frame times: in a fixed scenario target 95% at or below 20 ms and no interval above 50 ms. The release app exposes `--measure` and writes JSON; CI records but does not gate on machine-sensitive thresholds. By the owner's 2026-12-30 decision, a complete physical Mac baseline is deferred to alpha validation and must include first-after-boot, ten consecutive launches, and the memory-attribution outcome. The current CI reports and incomplete local attempts are recorded in [the M0 platform baseline](../desktop-performance-baseline.md). Measure a real Core i3 x64 device before M3 or M4.
11. **Platform and review targets:** Windows 10/11 x64 and macOS 13.3+ universal. CI runners cannot verify the minimum OS versions. By the owner's 2026-12-30 decision, M0 records the CI evidence and explicitly lists minimum-OS checks, visual review on macOS and Windows in Parallels, real offline startup/reconnect, and actual OS reduced-motion behavior as alpha validation gates to be performed by multiple testers on representative devices; unavailable checks remain gaps. The Windows installer uses Tauri's default WebView2 bootstrapper; decide whether an offline installer is needed before shops install the app. Re-estimate remaining milestones after M0.
12. **Planning process:** all decisions here are an initial direction. Before each milestone, run `/grill-with-docs` and discuss its scope, decisions, and acceptance criteria. Only then create that milestone's spec and tickets. Revisit these provisional choices when relevant.

## Consequences

- Windows testing needs a real x64 machine or an x64 VM for measurements. A VM (or Bottles) on Mac is enough for visual checks.
- Rust is needed for the server, and the team must review Rust code carefully. AI-written Rust still needs human review.
- The Tauri bundle is about 10 MB for the prototype (macOS release). Windows size is not measured yet.
- M0 CI runs Node and Rust toolchains on Windows and macOS runners. Android CI is decided during the post-M0 mobile spike.
- Milestone effort estimates are provisional; recalculate after M0 using actual delivery data.
- For visual Windows checks on Mac, use Parallels. Windows performance measurements require real x64 hardware; an Apple Silicon VM runs Windows ARM and is not a valid x64 performance target.

## Not verified yet

- Windows build and runtime (no Windows machine tested yet).
- Motion smoothness, which was checked only from the accessibility tree and static screenshots, not by recording frames.
- The Stage Manager and screen-lock issues seen during Orca-driven checks: screenshots of the Tauri window were not captured, and a release launch hit a locked screen.
- Android and iOS runtime behaviour of Tauri 2 mobile.
- Arabic translation quality of the UI library's strings.
