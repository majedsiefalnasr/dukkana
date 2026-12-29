# ADR 0001: UI framework and component stack

**Status:** Superseded in part by [ADR 0002](0002-ui-stack-react-tauri.md) (UI framework chosen: React + Tauri 2). The Flutter evidence below is kept as the comparison record.

## Context

Dukkana needs a shadcn-style component set for Flutter with right-to-left (RTL) Arabic support. Two candidates:

- `shadcn_flutter` 0.0.55 (pub.dev). Requires Dart >=3.13.0 and Flutter >=3.47.0.
- `forui` 0.28.1 (pub.dev). Requires Dart >=3.14.0 and Flutter >=3.50.0.

The Flutter and React prototype files were kept outside production code on the deleted local branch `feature/ui-prototype`. Their commits remain available by SHA as noted in ADR 0002; the working `prototype/` directory has been moved to the local Trash.

## Evidence gathered (2026-12-29)

- Environment: Flutter 3.50.1 (stable), Dart 3.14.0, macOS 27.3.
- Both prototypes build for web in release mode (`flutter build web --release`, exit 0).
- Both prototypes build for macOS debug (`flutter build macos --debug`, exit 0). The apps launched; a clean, separate screenshot of each app window was not captured.
- Both prototypes build for Android debug APK (`flutter build apk --debug`, exit 0). No Android device or emulator was available, so runtime rendering on Android was not checked.
- `flutter analyze lib`: 0 errors in both. Infos only (see below).
- Same mock data and two screens in each: a cashier screen and a stock list, with a bottom navigation bar. Both render RTL correctly in headless Chrome (cashier screenshots checked by eye).
- Layout observations:
  - `shadcn_flutter`: rows are readable and the cards look right in RTL.
  - `forui`: `FCard` with a plain `Text` child renders as a small pill-shaped box. Rows need a `Column`/`Row` child to look like proper cards. This is a prototype-level issue, not a blocker.
- Console: `shadcn_flutter` page logged `Bad state: RenderBox was not laid out` once at startup. The page still rendered. The cause is not yet traced.
- Deprecation info from the analyzer: both packages use `package:flutter/material.dart` localizations, which the analyzer flags as deprecated after Flutter 3.47. Affects both equally.

## Not verified yet

- Windows build and runtime. A Windows machine is required.
- Android runtime rendering on a device or emulator. APK builds succeeded, but no Android device or emulator was available.
- Arabic translation quality of each library's built-in strings. Earlier notes said `shadcn_flutter` ships an unreviewed Arabic translation; this has not been checked.
- Maintenance activity and issue responsiveness of each package.
- Component coverage beyond the few widgets used here.

## Options

1. **shadcn_flutter.** Looks closer to the shadcn style out of the box. Has its own `Scaffold`, `Card`, `NavigationBar` that clash with Material names (imports need care). Its `NavigationBar` uses `ValueKey` for selection, which is less obvious than an index.
2. **forui.** Smaller API surface for the screens used here. Needs a `FTheme` wrapper and `FTheme.neutral.light.touch`. Card layout needs more manual work in this prototype.

## Option 3 prototype: React + shadcn/ui + motion (web stack)

Added `prototype/react/` (Vite, React 19, TypeScript, Tailwind v4, shadcn/ui radix-nova, `motion`, `lucide-react`, Cairo font).

- Same mock data and two screens (cashier with +/- and pay, stock list), `dir="rtl"` on `<html>`.
- `pnpm build` passes (`tsc -b` and `vite build`).
- Screenshots taken with playwright-cli on `vite preview`: cashier and stock both render correctly RTL; tab switch works; out-of-stock badge shows.
- Motion (list stagger, animated total, tab indicator slide, press scale) is implemented but only checked by code and static screenshots, not by recording animation frames.
- Added Tauri 2 under `prototype/react/src-tauri/`; Rust 1.101.0 is installed. `pnpm tauri build --debug --bundles app` and `pnpm tauri build --bundles app` both pass on macOS; the release `.app` bundle is about 9.98 MiB.
- The first debug run exposed the cashier UI in Tauri's accessibility tree, but switching to stock left the content empty. Removed the tab-level `AnimatePresence` exit wait and set Vite `base: './'` for packaged asset paths.
- Runtime was verified on macOS through Tauri's accessibility tree for both cashier and stock screens. A standalone app screenshot was not captured, and motion was not frame-recorded. Android runtime remains unverified.

Visual result: the React prototype looks more finished than the Flutter ones at the same effort level. Caveat: the comparison is unequal in one way. The Flutter prototypes were built quickly without a design pass, and the React one used shadcn defaults, which are a known strong baseline.

## Recommendation

This recommendation is superseded by ADR 0002. The owner selected React + TypeScript + shadcn/ui + `motion` inside Tauri 2 as the initial project direction. Tauri 2 mobile will be evaluated in a post-M0 Android spike; Capacitor is not the current plan.

## Decision

See ADR 0002. Milestone-level details remain provisional and are revisited through `/grill-with-docs` before each milestone.
