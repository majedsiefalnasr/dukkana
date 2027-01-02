# M0 desktop dependency and asset review

Reviewed the #8 Tauri shell at `0db62f7` (unchanged in dependency manifests, lockfiles, and app assets at `fa9a00b`) against [ADR 0003](adr/0003-license-and-service-boundary.md), #7, and #12. Both application manifests (`package.json` and `src-tauri/Cargo.toml`) declare `AGPL-3.0-only`.

**Summary (original #8 snapshot).** Every external package version in the original lockfiles (484 total: 105 npm, 379 crates.io) has a declared license expression with a plausible route compatible with `AGPL-3.0-only`, subject to notice retention and MPL-2.0 file-level obligations. No GPLv2-only or proprietary license declaration was found in those lockfile manifests. App icon provenance is confirmed by the #8 implementer as an original programmatically generated asset (corroborated by pixel inspection; generator script not in Git). Before conveying Windows binaries publicly, two platform-level items require resolution: corresponding source / AGPL-3.0 compliance for Microsoft's statically linked `WebView2LoaderStatic.lib` (and carrying its `LICENSE.txt` / `NOTICE.txt`), plus verification of default static MSVC runtime linkage and NSIS installer payloads. This review does not authorize repository publication or binary distribution on its own.

The sections marked as the original #8 snapshot preserve that historical inventory. The post-#8 lockfile, bundled-font, and test-tooling refresh for #9–#11 follows below.

## JavaScript and build tools (original #8 snapshot)

`pnpm-lock.yaml` (`SHA-256: 5b6ab03593688fe8e6f0d6003b6763961d8d24739309c6f9bd7bcdb7014e08d8`) locks 105 package versions: 46 platform-independent packages, 14 platform-specific optional binaries for supported M0 targets (macOS arm64/x64 and Windows x64), and 45 optional binaries for other platforms (Linux, Android, FreeBSD, OpenHarmony, Windows arm64/ia32, WASI).

The runtime production dependency graph (`dependencies`) consists of four packages:

- `react@19.3.1` (`MIT`)
- `react-dom@19.3.1` (`MIT`)
- `scheduler@0.28.0` (`MIT`, via `react-dom`)
- `@tauri-apps/api@2.13.0` (`Apache-2.0 OR MIT`) — elect `MIT`

All remaining 101 packages are `devDependencies` (Vite 8.4.6, Rolldown 1.6.0, Lightning CSS 1.33.0, TypeScript 5.9.3, Oxlint 1.100.0, Vitest 5.1.2, `@tauri-apps/cli` 2.13.1, and platform bindings).

| Declared expression | Versions | Scope                                                                  |
| ------------------- | -------: | ---------------------------------------------------------------------- |
| `MIT`               |       75 | React, Vite, Rolldown, Vitest, Oxlint, and platform bindings           |
| `Apache-2.0 OR MIT` |       13 | `@tauri-apps/api`, `@tauri-apps/cli` 2.13.1, and CLI platform binaries |
| `Apache-2.0`        |        3 | `typescript@5.9.3`, `detect-libc@2.1.2`, `expect-type@1.4.0`           |
| `MPL-2.0`           |       12 | `lightningcss@1.33.0` and 11 platform binaries (via `vite`)            |
| `ISC`               |        1 | `picocolors@1.1.1`                                                     |
| `BSD-3-Clause`      |        1 | `source-map-js@1.3.0`                                                  |

- **Bundled output notices:** The local Vite build (`dist/assets/index-*.js`) includes Vite's module-preload helper and bundled React/Tauri runtime code, but strips `Copyright` and `@license` comments (`0` occurrences). Ship a separate third-party notices file with any distributed build covering Meta Platforms (React, React DOM, Scheduler), Tauri Apps Contributors (`@tauri-apps/api`), and any emitted Vite/Rolldown helper notices.
- **Lightning CSS (`MPL-2.0`):** Used only as build tooling via Vite (including macOS arm64/x64 and Windows x64 bindings); not linked into the shipped app. Re-evaluate only if redistributing build tooling itself.

## Rust dependencies (original #8 snapshot)

`src-tauri/Cargo.lock` (`SHA-256: f0ee33d5f9a34199238a8746e4fe01582f1ff2157fabf2820a23f9dcc09c2965`) locks 379 crates.io packages plus the local `dukkana` 0.1.0 crate. Core Tauri crates (`tauri` 2.13.1, `tauri-build` 2.8.1, `tauri-runtime-wry` 2.14.0, `wry` 0.58.2) declare `Apache-2.0 OR MIT`.

Across the three supported M0 desktop targets (with `--features tauri/custom-protocol`), the union covers **235** unique registry crates on `normal,build` edges and **152** on `normal,no-proc-macro` edges. The remaining **144** lockfile crates are for targets outside M0's Windows x64 / macOS universal scope (Linux GTK/WebKit2GTK/D-Bus, Android JNI/NDK, iOS UIKit, WASI/WASM, EFI) — including `r-efi` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`), `target-lexicon` (`Apache-2.0 WITH LLVM-exception`), `wasi`/`wasip2`/`wit-bindgen`, `libdbus-sys`/`dbus`, `webkit2gtk`/`gtk`, `libloading`, and `sync_wrapper`.

| Cargo target (`tauri/custom-protocol`) | `normal,build` crates | `normal,no-proc-macro` crates |
| -------------------------------------- | --------------------: | ----------------------------: |
| `x86_64-pc-windows-msvc`               |                   220 |                           127 |
| `x86_64-apple-darwin`                  |                   215 |                           131 |
| `aarch64-apple-darwin`                 |                   215 |                           131 |

Normal edges without procedural macros approximate runtime-linked Rust code, though build scripts and proc macros can emit code into the binary. These graphs were resolved on a macOS arm64 host, not measured from final linked artifacts on native CI runners.

The complete `Cargo.lock` (379 registry crates) groups by manifest `package.license` as follows (each count applies to the expression immediately before it):

| Group                 | Expressions and counts                                                                                                                                                          |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Single permissive     | `MIT` 94, `Apache-2.0` 2, `BSD-3-Clause` 2, `ISC` 1, `Zlib` 2, `Unicode-3.0` 18                                                                                                 |
| Disjunctive choices   | `MIT OR Apache-2.0` 168, `Apache-2.0 OR MIT` 34, `Unlicense OR MIT` 4, `0BSD OR MIT OR Apache-2.0` 1, `BSD-3-Clause OR MIT OR Apache-2.0` 2, `CC0-1.0 OR MIT-0 OR Apache-2.0` 1 |
| Additional choices    | `MIT OR Apache-2.0 OR Zlib` 2, `MIT OR Zlib OR Apache-2.0` 2, `Zlib OR Apache-2.0 OR MIT` 15, `MIT OR Apache-2.0 OR LGPL-2.1-or-later` 2                                        |
| Legacy slash notation | `MIT/Apache-2.0` 10, `Apache-2.0/MIT` 3, `Apache-2.0 / MIT` 1, `Unlicense/MIT` 2, `BSD-3-Clause/MIT` 1                                                                          |
| With exceptions       | `Apache-2.0 WITH LLVM-exception` 1, `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` 3                                                                                     |
| Conjunctive (`AND`)   | `Apache-2.0 AND MIT` 1, `BSD-3-Clause AND MIT` 1, `(MIT OR Apache-2.0) AND Unicode-3.0` 1                                                                                       |
| File-level copyleft   | `MPL-2.0` 5                                                                                                                                                                     |

Key Rust licensing obligations and caveats on supported M0 targets:

- **License election and legacy slash strings:** Prefer `MIT` wherever offered as an `OR` choice (and if `r-efi` ever enters a supported target, elect `MIT`). For legacy `/` expressions in supported targets, check the crate's packaged license files rather than assuming SPDX `OR` semantics: `brotli-decompressor` 6.4.2 (`BSD-3-Clause/MIT`) ships only a BSD-3-Clause `LICENSE` (Dropbox, Inc.), so retain its BSD-3-Clause notice.
- **Conjunctive (`AND`) crates:** Satisfy **both** licenses for `dpi` 0.1.2 (`Apache-2.0 AND MIT`, including `LICENSE-LIBM-MIT`) and `brotli` 9.1.6 (`BSD-3-Clause AND MIT`), both present in runtime graphs. Include `LICENSE-UNICODE` alongside the elected license for `unicode-ident` 1.0.27 (`(MIT OR Apache-2.0) AND Unicode-3.0`, build/proc-macro path).
- **Apache-2.0 and Unicode notices:** `tao` 0.38.0 is `Apache-2.0` only (in all three runtime graphs); retain Apache-2.0 terms and attribution. Retain Unicode-3.0 license notices for the 15 `icu_*` / `litemap` / `zerovec` / etc. runtime crates. Retain MIT/BSD/Zlib copyright and permission notices across linked crates.
- **Third-party example attribution:** `crossbeam-channel` 0.5.17 (in runtime graphs) includes `LICENSE-THIRD-PARTY` attributing `examples/matching.rs` to Stefan Nilsson under CC BY 3.0. This example is not compiled into the app binary; preserve the notice if redistributing the crate source.
- **MPL-2.0 crates:** All three supported targets pull `option-ext` 0.2.0 into the runtime graph (`dukkana -> tauri -> dirs -> dirs-sys -> option-ext`). Four additional MPL-2.0 crates (`cssparser` 0.38.0, `cssparser-macros` 0.7.1, `dtoa-short` 0.3.5, `selectors` 0.41.0) appear only on build/proc-macro edges. Under [MPL 2.0 §§1.5, 1.12, and 3](https://www.mozilla.org/en-US/MPL/2.0/), MPL-2.0 files may be combined in a Larger Work with `AGPL-3.0-only` unless marked "Incompatible With Secondary Licenses" (Exhibit B). None of the `.rs` files in these five crates carry an Exhibit B restriction (the Exhibit B text inside `LICENSE`/`LICENSE.txt` is only the standard MPL-2.0 template appendix; `selectors` 0.41.0 omits a standalone `LICENSE` file in its tarball but carries standard MPL-2.0 Exhibit A headers in `.rs` files). Historical commit provenance for Secondary License eligibility was not traced upstream. Before distributing binaries, include MPL-2.0 notices and keep the covered files (and any modifications) available in source form as required by MPL 2.0 §3.2.

## Post-#8 dependency and asset delta (#9–#11)

Reviewed the integration tree at `45c2995b7e473b7261ed2e974b6a12263bb89674` on 2026-12-30. The current lockfiles are `pnpm-lock.yaml` (`SHA-256: b9970c8e19808af2f076cc5d3a3afa43d87adf8e5b103076414f08d8a138c09f`) and `src-tauri/Cargo.lock` (`SHA-256: 4ff25d186d7a485b3f2676d004aad44bda27f00e17f983a4145dc1ce4c51d749`). They contain 355 npm package versions and 406 registry crates, plus the local Dukkana crate: 761 external package versions total, up from 105 npm and 379 registry crates in the original #8 snapshot. No original lock entries were removed or had integrity/checksum changes.

- All 355 npm lock integrity values matched local pnpm registry metadata. For the 250 new entries, 240 package manifests were also available locally and matched their pnpm file-index SHA-512; the ten remaining optional Tailwind Oxide [archive manifests and license files](third-party-licenses/npm-post8-inventory.md#optional-build-variants) were subsequently verified against SHA-512-locked npm tarballs. This does not inspect every file in every npm archive.
- All 27 newly added registry crate archives matched their Cargo.lock SHA-256 and each had a `package.license` expression in its packaged `Cargo.toml`. New expressions include 9 `MIT OR Apache-2.0`, 8 `MIT`, 4 `Apache-2.0 OR MIT`, 2 `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`, and one each `Apache-2.0`, `MIT AND BSD-3-Clause`, `Apache-2.0 OR BSL-1.0`, and legacy `MIT/Apache-2.0`. This checks archive identity and declared expressions, not final linked contents.

### Added production dependencies and bundled assets

- `@fontsource/cairo@6.0.0` declares `OFL-1.1`. `src/main.tsx` imports Arabic and Latin font files at weights 400, 500, 600 and 700; the Vite output contains eight WOFF2 files referenced by emitted CSS. Their SHA-512 values match the Cairo pnpm store index. The exact package-provided copyright and OFL-1.1 text is retained at [`docs/third-party-licenses/Cairo-OFL-1.1.txt`](third-party-licenses/Cairo-OFL-1.1.txt), SHA-256 `ce39edb04b690f144cd40dc59a1be26dcb089e539c8118289d1081cde4449d6f`. This license file is in the source repository only; no release installer or app bundle inclusion has been verified.
- `@tauri-apps/plugin-os@2.4.0` and `@tauri-apps/plugin-store@2.5.1` declare `MIT OR Apache-2.0`. `clsx@2.1.1`, `i18next@27.2.17`, `motion@15.0.3`, `react-i18next@18.0.5`, and `tailwind-merge@3.7.3` declare `MIT`. New runtime transitives `framer-motion@15.0.3`, `motion-dom@15.0.3`, `motion-utils@15.0.0`, and `html-parse-stringify@4.0.1` declare `MIT`.
- `@tailwindcss/vite@4.3.5` and `tailwindcss@4.3.5` are MIT build dependencies; the build emits CSS into the application. They are not runtime packages, but source and tooling redistribution still need their notices.
- The new Rust runtime plugins are `tauri-plugin-os@2.4.0` and `tauri-plugin-store@2.5.1` (`Apache-2.0 OR MIT`). Other direct crates used by measurement include `serde_json@1.0.157` (`MIT OR Apache-2.0`), `webview2-com@0.39.1` (`MIT`), and `windows@0.62.2` (`MIT OR Apache-2.0`). The existing `WebView2LoaderStatic.lib` source and AGPL Corresponding Source question is unchanged and unresolved; see the platform binary section below.

### Test-only tooling

`webdriverio@9.33.0` declares `MIT`. `tauri-plugin-wdio-webdriver@2.0.0` declares `MIT` and is enabled only by the `desktop-e2e` Cargo feature in the separate native test build. The release verifier checks the driver is absent from shipped builds; CI does not bundle the E2E application as the release app. New tooling transitives include `@promptbook/utils@0.69.5` (`CC-BY-4.0`), `jszip@3.10.2` (`MIT OR GPL-3.0-or-later`), `pako@1.0.11` (`MIT AND Zlib`), and `css-value@0.0.1`, whose package manifest omits a license field but whose README identifies MIT. Preserve these distinctions when reviewing source/tool distribution; this is not a statement that test dependencies are embedded in releases.

### Compatibility assessment status

The package-level evidence pass is recorded in the [npm inventory](third-party-licenses/npm-post8-inventory.md) and [Rust runtime inventory](third-party-licenses/rust-runtime-inventory.md). The pnpm and Cargo lockfile blobs are unchanged from integration commit `45c2995`; this is a review of the #9–#11 delta, not a new dependency update. The npm inventory classifies all 250 new entries: 12 production, 21 build-only, 216 WebdriverIO-only and one shared build/test package. The ten additional Tailwind Oxide manifests declare MIT, and all ten license files match the retained Tailwind Labs text. The 27 new crate archives match their lock checksums; the supported release graphs contain 162 unique runtime crate versions across Windows x64 and both macOS architectures. The retained archive-file manifest contains 283 actual license/notice files for 149 packages; 13 archives have no license/notice document. The two `objc2-foundation` source files previously counted by filename are code, not license documents. These inventories record package metadata and targeted source-file evidence, not a complete audit of every npm archive file or emitted native object.

The local frontend build and `vite build --sourcemap` succeeded. The emitted app contains eight Cairo WOFF2 files, generated Tailwind CSS and 13 JavaScript package directories: `@tauri-apps/api`, `@tauri-apps/plugin-os`, `@tauri-apps/plugin-store`, `clsx`, `framer-motion`, `i18next`, `motion-dom`, `motion-utils`, `react`, `react-dom`, `react-i18next`, `scheduler`, and `tailwind-merge`. No copyright/license markers were found in emitted JavaScript or CSS, so their notices cannot be inferred from bundled headers. The eight fonts' exact package OFL-1.1 file remains at [`Cairo-OFL-1.1.txt`](third-party-licenses/Cairo-OFL-1.1.txt).

Two test/tool findings need resolution before claiming the _tooling itself_ has complete compatibility and notice coverage: `@pkgjs/parseargs@0.11.0` declares MIT in `package.json` while its package `LICENSE` contains Apache-2.0 text; `cliui@8.0.1` declares ISC while `build/lib/string-utils.js` carries an Artistic-2.0 attribution whose full text was not found in the package. They are WebdriverIO-side, outside the application release graph. Other test-only source material has conditions or provenance to preserve if it is redistributed as tooling: `@promptbook/utils@0.69.5` CC-BY-4.0, `pako@1.0.11` MIT AND Zlib, JSZip's offered MIT option, `compress-commons@7.0.1`'s Apache Commons/OpenJDK-derived logic, and Unicode/test fixtures. `boolbase@1.0.0` (ISC) and `eastasianwidth@0.2.0` (MIT) have no full license text in their supplied packages. The [npm follow-up](third-party-licenses/npm-post8-inventory.md#conflicts-and-missing-evidence) retains the upstream `boolbase` ISC notice, npm's Artistic text referenced by `cliui`, the later `parseargs` MIT correction, and post-release maintainer evidence identifying an MIT notice for Komagata's contributions to unmodified `eastasianwidth@0.2.0`. None of these supplemental files are members of or retroactively change the locked archives. The `eastasianwidth` evidence also does not establish coverage across all contributors or a legal compatibility conclusion.

The new runtime crates include MIT-only `os_info@3.15.0` and `nix@0.31.4`, Apache-2.0-only `gethostname@1.1.0`, and packages offering MIT/Apache alternatives. macOS graphs also include `errno@0.3.15` (`MIT OR Apache-2.0`) and `rustix@1.1.7` (`Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`). `tauri-plugin@2.8.1` is a build/proc-macro dependency. Its archive omits standalone license texts, but its `.cargo_vcs_info.json` pins upstream Tauri commit `e8a798648533627cda58889c09ec970a47e56dc8`; the root `LICENSE-MIT` and `LICENSE-APACHE-2.0` at that commit match cached Tauri crate files byte-for-byte (SHA-256 `9dd42ea92cff2ede5cd477cbfcce051b2d0115c0ac7f368ee88cb545055dff1d` and `0d542e0c8804e39aa7f37eb00da5a762149dc682d7829451287e11b938e94594`). The release graph also retains the previously recorded MPL-2.0, Unicode, `AND`, BSD, Zlib and WebView2-specific conditions. These findings do not constitute a legal compatibility conclusion.

### Remaining notice and reporting gaps

The [source inventories](third-party-licenses/) are evidence, not the finished notice bundle. A self-contained notice set is not yet configured under `bundle.resources`; [Tauri v2 resource documentation](https://v2.tauri.app/develop/resources/) describes source-to-resource mappings. Neither platform's final app/installer has been checked for notice inclusion. The review must still preserve the full license/NOTICE files for emitted JS/CSS/font and Rust components, include the Microsoft WebView2 SDK `LICENSE.txt` and `NOTICE.txt`, and confirm what is actually in the Windows NSIS and universal macOS artifacts. [Windows source notices](research/windows-distribution-and-reporting-gates.md#retained-windows-source-notices) include Microsoft's SDK texts and the NSIS, Modern UI 2, NSISdl and plugin license files. The [historical installer comparison](research/windows-distribution-and-reporting-gates.md#inspected-nsis-payload) identified the stub code, six plugin DLLs, wizard bitmap, patched app and uninstaller data at `d1fa037`; the standalone executable imported dynamic UCRT but no VCRUNTIME DLL. The `WebView2LoaderStatic.lib` Corresponding Source/System Library question, exact MSVC linker inputs and terms, installer obligations and final artifact reviews remain unresolved. Issue #12 is closed with these distribution and notice gaps recorded; closure is not compatibility or distribution clearance.

At the 2026-12-30 check, `SECURITY.md` named the future private vulnerability-reporting form conditionally and gave authorized collaborators the owner's existing private channel. The repository was private at that check, and the GitHub private-vulnerability-reporting endpoint returned HTTP 404. This confirmed neither a working form nor the reason for the 404. The owner made the repository public later on 2026-12-30. The current API setting reports `enabled: true`, but no report was submitted, so end-to-end reportability remains unverified.

## Formatting tool added in #25

`prettier@3.10.3` is a development-only formatter. Its npm manifest declares MIT. The npm registry SHA-512 integrity matches the new lock entry. It adds one package version (356 npm versions total) and no transitive lock entries. The updated `pnpm-lock.yaml` has SHA-256 `e55954afe3e272aec1fc0e25ccde3f3315e8d2a89529b2dae356f2b8098b2049`. The Rust graph and desktop runtime dependencies are unchanged.

The installed package includes bundled code. Retain both files unchanged if redistributing the tool. The [MIT license](third-party-licenses/npm/prettier-3.10.3-LICENSE) has SHA-256 `b0f2417199889f1c0d28ec4e0244eacf1a15de5819d61f641dd7d8f45153ac9c`. The [bundled dependency notices](third-party-licenses/npm/prettier-3.10.3-THIRD-PARTY-NOTICES.md) have SHA-256 `5321c18612f8d72985609157ad87017df9d344619cb284126611b50a371046f9`. Both copies match the installed files byte for byte.

## Assets and app icon provenance

`src-tauri/tauri.conf.json` configures three tracked icon files under `src-tauri/icons/` (all introduced in `0db62f7`):

| File                        | Dimensions / format                 | SHA-256                                                            |
| --------------------------- | ----------------------------------- | ------------------------------------------------------------------ |
| `src-tauri/icons/icon.png`  | 512×512, 8-bit RGBA PNG             | `3909b9c9a31e22701249611af9fb1972e1d1fde7a26db0d151014f00f69f377c` |
| `src-tauri/icons/icon.icns` | 1024×1024 max, macOS ICNS           | `fa6aba60d9854f90a41f1ef4ecdeb8fdeeabc1941d22c4ca47ca50416fc389cd` |
| `src-tauri/icons/icon.ico`  | 6-entry Windows ICO (up to 256×256) | `2fbcca6bd7ac5805671facd95aaa5da8d400fb625aede1b3fc847fe4ddd2f390` |

- **Provenance:** Confirmed by the #8 implementer as an original programmatically generated placeholder asset: a transparent 512×512 RGBA PNG with a navy rounded rectangle (`#1f2937`) and white inner border created with Pillow 13.0.0, with `.ico` and `.icns` generated via `pnpm tauri icon src-tauri/icons/icon.png --output src-tauri/icons` (`@tauri-apps/cli` 2.13.1), using no external assets.
- **Independent verification & limit:** Direct inspection of `icon.png` confirms 512×512 8-bit RGBA (`color_type=6`), no embedded PNG text metadata chunks, and sampled pixel colors matching `#000000(a=0)`, `#1f2937(a=255)`, and `#ffffff(a=255)`. Because the Pillow generator script is not committed in Git, origin rests on the implementer's attestation corroborated by these bytes. At the original #8 snapshot, no additional images, SVGs, or font files were referenced in `index.html` or `src/main.tsx`; the Cairo font assets introduced in #9 are documented in the post-#8 delta above.

## Platform binary and installer components

- **`webview2-com-sys` 0.39.1 (`WebView2LoaderStatic.lib`):** The crate declares `MIT`, but its `src/lib.rs` statically links `WebView2LoaderStatic` on `target_env = "msvc"` and bundles Microsoft's prebuilt `.lib` / `.dll` binaries without Microsoft's license or notice files. `x64/WebView2LoaderStatic.lib` in the crate matches `build/native/x64/WebView2LoaderStatic.lib` in [Microsoft.Web.WebView2 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47) byte-for-byte (`SHA-256: 89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`). That NuGet package ships a Microsoft BSD-3-Clause-style `LICENSE.txt` and a `NOTICE.txt` (including third-party notices such as Antlr3.Runtime BSD-3-Clause and Microsoft's open-source/LGPL reverse-engineering notice).
  - **Unknown / decision required before Windows binary distribution:** Neither the crate nor the NuGet package provides source code for `WebView2LoaderStatic.lib`. Static linkage into an `AGPL-3.0-only` executable raises an unresolved Corresponding Source question under [AGPL-3.0 §§1 and 6](https://spdx.org/licenses/AGPL-3.0-only.html): whether `WebView2LoaderStatic.lib` qualifies as a System Library (typically disputed for third-party SDK static loaders) or whether public source is available. Before distributing Windows binaries publicly, retain Microsoft's `LICENSE.txt` and `NOTICE.txt`, and decide on a compliant path (e.g., verify source availability or System Library eligibility with legal counsel, switch to dynamic loading / an alternative loader path if viable, or evaluate an explicit AGPL-3.0 §7 Additional Permission if all copyright holders agree), then re-review.
- **Windows installer and C runtime defaults:** `tauri-utils` 2.11.1 defaults to `DownloadBootstrapper` for the Microsoft WebView2 Runtime (kept separate from the statically linked loader) and `staticVCRuntime: true` (linking MSVC runtime via `static_vcruntime` 3.0.0). Before shipping Windows installers publicly, inspect the built NSIS installer to inventory embedded NSIS plugins/stubs, verify Microsoft's WebView2 Runtime and Visual C++ runtime redistribution terms, and confirm System Library applicability for static MSVC runtime linkage under AGPL-3.0 §1.
- **macOS `.app` bundle:** macOS relies on system WebKit (OS-provided). Before shipping macOS releases publicly, inspect the final universal `.app` bundle (`otool -L` and bundle contents) to confirm no unexpected third-party binaries or frameworks are embedded.

## Remediation checklist before publication and distribution

1. **Before #8 acceptance (code/repo level):** No blocking license conflict in source manifests; icon provenance is attested as original. Optional cleanup: keep or commit a small icon generator script if reproducible asset provenance in Git is desired, and replace the placeholder icon before public product launch (per ADR 0003, trademarks are outside AGPL-3.0).
2. **Source repository visibility (owner decision recorded 2026-12-30):** The source review and visibility decision are documented in [`repository-safety-review.md`](repository-safety-review.md). Refresh full-history and Actions-log evidence against the current tree before making any later visibility decision; the recorded scans do not cover future commits, expired logs or inaccessible refs. Unresolved package compatibility and notice questions remain separately recorded and are not cleared by source visibility.
3. **Before distributing release binaries:**
   - Resolve the `WebView2LoaderStatic.lib` AGPL-3.0 Corresponding Source question and verify static MSVC runtime + NSIS installer payload licensing.
   - Ship a complete third-party notices bundle covering JS runtime deps (React, React DOM, Scheduler, `@tauri-apps/api`, Vite/Rolldown emitted helpers), Rust runtime/emitted deps (MIT, Apache-2.0 including `tao`, BSD-3-Clause including `brotli`/`brotli-decompressor`, Zlib, Unicode-3.0, dual `AND` crates `dpi`/`brotli`, MPL-2.0 `option-ext`), and Microsoft WebView2 SDK `LICENSE.txt` / `NOTICE.txt`.
   - Provide Corresponding Source (including build scripts) per AGPL-3.0 §6 and MPL-2.0 §3.2, and re-run this review whenever dependencies, Cargo features, or bundle targets change.

## Reproducible verification steps and limits

1. **npm lockfile (`0db62f7`):** Enumerate all 105 `packages` entries in `pnpm-lock.yaml`, compare each exact `name@version` `dist.integrity` in local pnpm metadata cache or public npm registry version metadata against the lockfile's SHA-512 integrity, and group by `license`. All 105 matched. _Limit:_ validates manifest declarations and integrity metadata without unpacking and auditing every file inside all 105 npm tarballs.
2. **Cargo lockfile (`0db62f7`):** For all 379 registry entries in `src-tauri/Cargo.lock`, read the local `.crate` cache or `https://static.crates.io/crates/{name}/{name}-{version}.crate`, verify SHA-256 against `checksum`, extract `{name}-{version}/Cargo.toml`, and tally `package.license`. All 379 matched. Inspect packaged license/notice files and `.rs` headers for `MPL-2.0`, `AND`, legacy `/`, `crossbeam-channel`, `tao`, and `webview2-com-sys`.
3. **Supported-platform Cargo graphs:** From `src-tauri/` with Cargo 1.101.0, run for each target (`x86_64-pc-windows-msvc`, `x86_64-apple-darwin`, `aarch64-apple-darwin`), deduplicating by `name version` and excluding `dukkana`:
   ```sh
   cargo tree --locked --target "$target" --features tauri/custom-protocol \
     --edges normal,build --prefix none --format '{p}|{l}'
   ```
   Repeat with `--edges normal,no-proc-macro`.
4. **WebView2 binary match:** Compare SHA-256 of `x64/WebView2LoaderStatic.lib` inside `webview2-com-sys-0.39.1.crate` against `build/native/x64/WebView2LoaderStatic.lib` in NuGet `Microsoft.Web.WebView2.1.0.3800.47.nupkg` (`89c6b872...`).
5. **Icon verification:** Compute SHA-256 of the three tracked icons under `src-tauri/icons/` and parse `icon.png` IHDR/IDAT chunks to confirm dimensions, color type, absence of text chunks, and sampled RGBA colors.

**Explicit exclusions:** This review does not constitute legal advice and does not cover a full file-by-file copyright/license scan of the original #8 snapshot's 484 package versions or the refreshed 761 external lockfile versions, inspection of final CI-built Windows `.exe`/NSIS or macOS universal `.app` binaries, a complete shipped notices bundle, GitHub Actions workflow third-party actions, full Git history / Actions-log secret checks, or the owner's separate visibility decision under #12.
