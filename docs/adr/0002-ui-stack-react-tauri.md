# ADR 0002: UI and app stack: React + Tauri 2, Rust server

**Status:** Direction accepted for now (owner decision, 2026-12-29); details remain provisional and are revisited in `/grill-with-docs` before each milestone. Supersedes the UI framework part of ADR 0001.

## Context

ADR 0001 compared Flutter (shadcn_flutter, forui) with a React prototype. The React prototype looked more finished, and the owner works mainly in React. Motion quality and performance are the owner's main concerns.

The prototype was built and checked on macOS only. Evidence and its limits are in ADR 0001. The prototype commits are on the deleted branch `feature/ui-prototype`; reference SHAs: `b19a588`, `3257eaa`, `7ab77d6`, `a05e8ae`, `284b0e1` (recoverable with `git reflog` or by SHA while Git still has the objects).

## Decision

1. **UI:** React + TypeScript + shadcn/ui + `motion`, inside **Tauri 2**. Replaces Flutter.
2. **Platforms, in order:** Windows x64 and macOS universal (Intel and Apple Silicon) at the same time, built in CI from day one. Then Android, then iOS later. Tauri 2 mobile is the first candidate for Android; Capacitor is not needed unless the Tauri 2 mobile prototype fails.
3. **Server:** written in Rust inside the Tauri backend. No separate runtime is shipped.
4. **Database and encryption:** SQLite. Sensitive fields are encrypted with AES-GCM; the key is stored in Keychain (macOS) or DPAPI (Windows). SQLCipher is reviewed in M10.
5. **Performance acceptance (to be measured, numbers can change after the first measurement):** reference device Core i3 with 4 to 8 GB RAM; 60 frames per second without jank; app opens in under 2 seconds; memory under 200 MB. Measurements run on x64 hardware only. An Apple Silicon VM running Windows is ARM64 and is not used for performance numbers.
6. **Motion rules:** animate only `transform` and `opacity`; respect the OS "reduce motion" setting; check every motion on both WebView2 (Windows) and WebKit (macOS), since rendering differs.
7. **M0 scope:** technical skeleton only: empty Tauri shell with RTL, Arabic/English setup, performance measurement tool, and CI for Windows x64 and macOS universal. No cashier feature or business-data storage. Android is validated in a short Tauri 2 mobile spike after M0, including build, runtime, and CI feasibility, before mobile features begin.
8. **Planning process:** all decisions here are an initial direction. Before each milestone, run `/grill-with-docs` and discuss its scope, decisions, and acceptance criteria. Only then create that milestone's spec and tickets. Revisit these provisional choices when relevant.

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
