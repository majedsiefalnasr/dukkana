# Third-party license evidence

This directory preserves upstream license evidence for the locked M0 dependencies. It is not a completed runtime notice bundle and is not a legal compatibility or distribution clearance.

- [`npm-post8-inventory.md`](npm-post8-inventory.md) records the package-level npm evidence, scopes, [supplemental tooling texts](npm/upstream/) and unresolved test/build-tool findings.
- [`windows/`](windows/) preserves the Microsoft WebView2 SDK, NSIS (including Modern UI 2 and NSISdl) and Tauri plugin notices. See the [archive hashes and member paths](../research/windows-distribution-and-reporting-gates.md#retained-windows-source-notices) and [inspected installer](../research/windows-distribution-and-reporting-gates.md#inspected-nsis-payload).
- [`npm-release-files.md`](npm-release-files.md) records exact npm license files retained for the frontend packages and their SHA-256 values.
- [`rust-runtime-inventory.md`](rust-runtime-inventory.md) lists the 162 crate versions in the supported release runtime graphs.
- [`rust-runtime-files.md`](rust-runtime-files.md) records the exact license/notice files copied from checksum-verified crate archives.
- [`upstream-license-sources.md`](upstream-license-sources.md) records crates whose archives omit license texts and the exact pinned upstream evidence found so far.
- [`Cairo-OFL-1.1.txt`](Cairo-OFL-1.1.txt) is the byte-exact Cairo font license. The two `matchit` files and two `serde_urlencoded` files apply to the separate test-only WebDriver graph, not the release runtime graph.

The `bundle.resources` configuration does not currently include these files. Before binary distribution, resolve the documented package and platform gaps, assemble a self-contained user-readable notice set, add it to the app and installer resources, and inspect final Windows and universal macOS artifacts. The source-tree files alone do not establish that any notice reaches users.
