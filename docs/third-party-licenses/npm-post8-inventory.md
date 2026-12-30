# npm additions after #8

**Source inventory for #12, 2026-12-30.** The [dependency review](../m0-dependency-review.md#post-8-dependency-and-asset-delta-911) compares the #8 lockfile at `0db62f7` (105 versions) with the integration snapshot at `45c2995` (355). The 250 additions were already present at `45c2995`. The lockfile at `a6e3c58` has the same Git blob, `bcd9e5998e990b623e6ad59e098496594de4b42f`.

## Scope and evidence

The count uses unique `name@version` keys from `packages` in [pnpm-lock.yaml](../../pnpm-lock.yaml). Starting at the root [package.json](../../package.json) importer, the scan followed resolved `snapshots` dependencies and optional dependencies, including aliases and peer-specific resolutions. The table counts each version once. Production means reachable from a root dependency. Build and test labels describe the development tools that reach the remaining versions.

| Scope | Direct | Transitive | Total |
| --- | ---: | ---: | ---: |
| Production | 8 | 4 | 12 |
| Build only, through Tailwind | 2 | 19 | 21 |
| Test only, through WebdriverIO | 1 | 215 | 216 |
| Shared build and test | 0 | 1 | 1 |
| **Total** | **11** | **239** | **250** |

The scan matched 240 cached `package.json` names and versions to the lockfile and checked SHA-512 values for 7,819 cached files against their pnpm file indexes. It screened filenames and text for license, notice, copyright and provenance markers, then checked selected package files and READMEs. A follow-up checked the ten remaining manifests directly in [registry archives](#optional-build-variants). Package paths below are relative to the named package version.

These checks support a source inventory. They do not verify every archive against its original tarball, resolve every copied fragment, identify everything inside native or WebAssembly binaries, or establish which files reach an app or installer. A source checkout that references packages and a distribution that includes dependency copies have different contents. Reconcile notices against the actual files supplied, including any vendored tools and generated assets. This review makes no license election or legal compatibility determination.

## Declared expressions

Counts retain each manifest expression, including parentheses. The MIT count includes 169 cached manifests and ten additional archive manifests. The absent field stays separate even though the package README supplies MIT terms.

| Expression | Production | Build only | Test only | Shared | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| `MIT` | 9 | 20 | 149 | 1 | 179 |
| `ISC` | 0 | 0 | 20 | 0 | 20 |
| `Apache-2.0` | 0 | 0 | 15 | 0 | 15 |
| `BSD-2-Clause` | 0 | 0 | 15 | 0 | 15 |
| `BlueOak-1.0.0` | 0 | 1 | 6 | 0 | 7 |
| `BSD-3-Clause` | 0 | 0 | 4 | 0 | 4 |
| `MIT OR Apache-2.0` | 2 | 0 | 0 | 0 | 2 |
| `(MIT OR CC0-1.0)` | 0 | 0 | 2 | 0 | 2 |
| `OFL-1.1` | 1 | 0 | 0 | 0 | 1 |
| `CC-BY-4.0` | 0 | 0 | 1 | 0 | 1 |
| `(MIT OR GPL-3.0-or-later)` | 0 | 0 | 1 | 0 | 1 |
| `(MIT AND Zlib)` | 0 | 0 | 1 | 0 | 1 |
| `0BSD` | 0 | 0 | 1 | 0 | 1 |
| Missing field | 0 | 0 | 1 | 0 | 1 |
| **Total** | **12** | **21** | **216** | **1** | **250** |

For redistributed copies, retain the package-specific copyright and permission notices for MIT and ISC. Preserve BSD copyright, conditions and disclaimers in source and accompanying binary materials, and respect the BSD-3-Clause non-endorsement condition. For Apache-2.0, provide the license, retain applicable attribution and other notices, carry relevant `NOTICE` content and identify changed files. File-level credits can add to the manifest terms.

## Production packages

| Relationship | Expression | Packages |
| --- | --- | --- |
| Direct | `OFL-1.1` | `@fontsource/cairo@6.0.0` |
| Direct | `MIT OR Apache-2.0` | `@tauri-apps/plugin-os@2.4.0`, `@tauri-apps/plugin-store@2.5.1` |
| Direct | `MIT` | `clsx@2.1.1`, `i18next@27.2.17`, `motion@15.0.3`, `react-i18next@18.0.5`, `tailwind-merge@3.7.3` |
| Transitive | `MIT` | `framer-motion@15.0.3`, `html-parse-stringify@4.0.1`, `motion-dom@15.0.3`, `motion-utils@15.0.0` |

- Carry the [Cairo copyright and OFL](Cairo-OFL-1.1.txt) with the fonts. The OFL covers font derivatives, restricts standalone sale and addresses reserved names for modified versions. The source copy alone does not establish installer inclusion.
- The Tauri plugins offer a choice. Their `LICENSE.spdx` files contain metadata. Keep the applicable license text and copyright statements from `README.md`, `LICENSE.spdx` and `dist-js/index.js` for The Tauri Programme within The Commons Conservancy.
- `tailwind-merge@3.7.3` credits Luke Edwards for modified clsx v1.2.1 code in `src/lib/tw-join.ts` lines 2–8. `framer-motion@15.0.3` includes React's Facebook MIT header in `dist/framer-motion.dev.js` lines 28–34. Preserve credits with copied portions. `motion-utils@15.0.0` and `motion-dom@15.0.3` identify adaptations of array-move and the mjackson/5311256 gist in `dist/cjs/index.js` lines 14 and 1259 respectively. Verify upstream details for redistributed portions.

## Build and shared tooling

`@tailwindcss/vite@4.3.5` and `tailwindcss@4.3.5` are direct MIT build tools. Preserve the Tailwind notice in emitted CSS. The only shared addition is `jiti@2.7.0` (MIT), reached through `@tailwindcss/node`, `@wdio/config` and Vite's optional edge. Its `dist/babel.cjs` line 191 credits Facebook's MIT Babel helper. The build-only `enhanced-resolve@5.27.3` (MIT) credits Sindre Sorhus in `lib/util/strip-json-comments.js`.

`@tailwindcss/oxide-wasm32-wasi@4.3.5` (MIT, optional build tool) lacks a root license text. Its `node_modules` contains MIT packages `@emnapi/core@1.11.3`, `@emnapi/runtime@1.11.3`, `@emnapi/wasi-threads@1.2.3`, `@napi-rs/wasm-runtime@1.2.2`, `@tybys/wasm-util@0.10.3` and `tslib@2.8.1` (0BSD). These embedded copies are outside the count of 250 lockfile additions. Check missing texts, retain supplied nested notices and the credits in `node_modules/@napi-rs/wasm-runtime/dist/fs.js`, and verify binary contents before distributing the tool.

### Optional build variants

For all ten below, the [npm registry](https://registry.npmjs.org/) tarballs (`@tailwindcss/<name>/-/<name>-4.3.5.tgz`) matched the lockfile SHA-512. Each `package/package.json` matched the name, version and MIT declaration. All ten `package/LICENSE` files match the retained [Tailwind Labs MIT text](npm/tailwindcss-4.3.5-LICENSE) byte-for-byte (SHA-256 `60e0b68c0f35c078eef3a5d29419d0b03ff84ec1df9c3f9d6e39a519a5ae7985`). This does not identify components inside the native `.node` files.

- `@tailwindcss/oxide-android-arm64@4.3.5`
- `@tailwindcss/oxide-darwin-x64@4.3.5`
- `@tailwindcss/oxide-freebsd-x64@4.3.5`
- `@tailwindcss/oxide-linux-arm-gnueabihf@4.3.5`
- `@tailwindcss/oxide-linux-arm64-gnu@4.3.5`
- `@tailwindcss/oxide-linux-arm64-musl@4.3.5`
- `@tailwindcss/oxide-linux-x64-gnu@4.3.5`
- `@tailwindcss/oxide-linux-x64-musl@4.3.5`
- `@tailwindcss/oxide-win32-arm64-msvc@4.3.5`
- `@tailwindcss/oxide-win32-x64-msvc@4.3.5`

### Blue Oak notices

The `LICENSE.md` files require recipients of any portion to receive the license text or [the Blue Oak 1.0.0 link](https://blueoakcouncil.org/license/1.0.0). This covers build-only `graceful-fs@4.2.12` and test-only `isexe@4.0.0`, `jackspeak@3.4.3`, `minimatch@10.2.6`, `minipass@7.1.3`, `package-json-from-dist@1.0.1` and `path-scurry@1.11.1`. The `package-json-from-dist` license defers to individual licenses under `src/`. No such files appeared in this package.

## Test-only tooling

`webdriverio@9.33.0` is the direct test dependency. All other packages in this section are transitive through it. These findings concern copies of the tools, their sources or their embedded components. The graph does not establish their presence in a production build.

### Attribution, choices and combined terms

| Package and expression | Package evidence and action for redistribution |
| --- | --- |
| `@promptbook/utils@0.69.5` · `CC-BY-4.0` | Reached through `@wdio/utils` and `locate-app`. `README.md` line 547 credits [Promptbook](https://github.com/webgptorg/promptbook) by [Pavol Hejný](https://github.com/hejny/) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Preserve the supplied attribution, links, notices, disclaimers and prior change indications. Identify modifications and avoid added restrictions. There is no root license file. Retain the Microsoft helper credit and Apache-2.0 diacritics notice in `esm/index.es.js` (lines 438–451 for the latter). |
| `jszip@3.10.2` · `(MIT OR GPL-3.0-or-later)` | `LICENSE.markdown` lines 1–26 explicitly offer MIT. That option carries the four-author MIT notice. The bundled `dist/jszip.js` also contains pako code. |
| `pako@1.0.11` · `(MIT AND Zlib)` | Reached through JSZip. Keep the root MIT `LICENSE` and the separate Zlib notices in `lib/zlib/README` and `lib/zlib/*.js` crediting Jean-loup Gailly, Mark Adler, Vitaly Puzrin and Andrey Tupitsin. Preserve the Zlib source notice unchanged, identify altered source and avoid misrepresenting origin. |
| `type-fest@4.26.0`, `type-fest@4.41.0` · `(MIT OR CC0-1.0)` | Both offer alternatives. The earlier `readme.md` line 1006 repeats the expression without standalone license files. The later version supplies `license-cc0` and `license-mit`. Record the option used and obtain the corresponding version's notice if using MIT. |
| `css-value@0.0.1` · missing field | `Readme.md` lines 6 onward contain the full 2012 TJ Holowaychuk MIT grant. Use that text while retaining the missing manifest field in the inventory. |
| `degenerator@5.0.1`, `isarray@1.0.0` · `MIT` | Full MIT notices appear in `README.md` starting at lines 93 and 38 respectively. |
| `tslib@2.9.1` · `0BSD` | `LICENSE.txt` and `CopyrightNotice.txt` supply Microsoft's notice. The text has no express notice-retention condition. |

### Conflicts and missing evidence

The first four tarballs below matched their lockfile SHA-512. Where present, the source commit comes from the version's npm registry `gitHead`. [`npm/upstream/`](npm/upstream/) preserves supplemental texts separately from release package files.

| Package and expression | Evidence and remaining check |
| --- | --- |
| `@pkgjs/parseargs@0.11.0` · `MIT` | Optional via `jackspeak`. The [release commit](https://github.com/pkgjs/parseargs/blob/1e3a94a5f8fd42e7b56ac4a672adcb224ee3c9ff/LICENSE) and archive contain Apache-2.0 text (SHA-256 `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4`). After [consulting contributors](https://github.com/pkgjs/parseargs/issues/162), upstream [changed the root text to MIT](https://github.com/pkgjs/parseargs/commit/8c4e0b960f2e7629b8fba99486b61faa67e7b509). The [later text](npm/upstream/parseargs-8c4e0b9-LICENSE) (SHA-256 `b62ead04e7ca56baea1b457d02ef142ad72711ae0f4addaf15bb0c168806cea6`) is not the packaged license. Keep the archive evidence and Node.js MIT terms in `internal/primordials.js`; verify applicability to 0.11.0 rather than inferring dual licensing. |
| `boolbase@1.0.0` · `ISC` | The [upstream commit adding LICENSE](https://github.com/fb55/boolbase/commit/be0bcd8a4e917a0a5895e95b523fbbed05a64871) still declares 1.0.0. `index.js` and `README.md` match the archive exactly; only `scripts` differs in the parsed manifest. The registry supplies no `gitHead`. Retained [ISC notice](npm/upstream/boolbase-1.0.0-LICENSE), SHA-256 `cdf4d87ae0a6c160227263bf4e39a0a10e30e89ae7256e0f7ac7bde0836552c6`, is upstream evidence, not a file from the tarball. |
| `eastasianwidth@0.2.0` · `MIT` | The [registry tarball](https://registry.npmjs.org/eastasianwidth/-/eastasianwidth-0.2.0.tgz) SHA-512 matches `pnpm-lock.yaml` (`I88TYZWc9XiYHRQ4/3c5rjjfgkjhLyW2luGIheGERbNQ6OY7yTybanSpDXZa8y7VUP9YmDcYa+eyq4ca7iLqWA==`); its only files are `package.json`, `eastasianwidth.js` and `README.md`. The [pinned source tree](https://github.com/komagata/eastasianwidth/tree/b89f04d44dc786885615e94cd6e2ba1ef7866fa4) likewise has no license file. In [public maintainer notes](https://github.com/komagata/eastasianwidth/blob/f42b1e7b2a403d2050dda1141211b4e198e50e70/LICENSE-NOTES.md), retained at [npm/upstream/eastasianwidth-f42b1e7-LICENSE-NOTES.md](npm/upstream/eastasianwidth-f42b1e7-LICENSE-NOTES.md) (SHA-256 `652d0486b433ecd1e91c2a933f6d320f651bda1d7bb32ba50a48cf7329bb81b3`), Masaki Komagata identifies [MIT-LICENSE.txt from commit `1d41951`](https://github.com/komagata/eastasianwidth/blob/1d41951a59d63fb2d77cda021050fc070cae424a/MIT-LICENSE.txt) as the complete MIT notice for his contributions to unmodified 0.2.0, as explicitly scoped in his [issue #18 comment](https://github.com/komagata/eastasianwidth/issues/18#issuecomment-6355968866); the exact text is retained at [npm/upstream/eastasianwidth-1d41951-MIT-LICENSE.txt](npm/upstream/eastasianwidth-1d41951-MIT-LICENSE.txt) (SHA-256 `94aa6016fb9d436508366433e9caba061443ca58f4c7eb515caec7badf90ae5a`). The notes also report a private email from the original author about previously published versions; that email is not independently verifiable here. The [article addendum](https://takenspc.hatenadiary.org/entry/20111126/1322252878) separately records individual permission for the package and MIT terms for new use of its code. These are post-release records, not tarball members; sufficiency across all pre-0.2.0 contributors is not established. |
| `cliui@8.0.1` · `ISC` | `build/lib/string-utils.js` and [upstream TypeScript](https://github.com/yargs/cliui/blob/a214f7eedf23feba70519ec7d389baa9dc40682b/lib/string-utils.ts#L5-L14) credit [npm's ansi-trim](https://github.com/npm/cli/blob/4c65cd952bc8627811735bea76b9b110cc4fc80e/lib/utils/ansi-trim.js). The same regex and replacement appear as a module-level regex and `stripAnsi` rather than a function-local regex in `ansiTrim`. Retained [npm license](npm/upstream/cliui-8.0.1-npm-cli-LICENSE), SHA-256 `7610d223851f421d315df5e77974f1c68a04b97e02060e5bbbcf13d95e3ca257`, includes [Artistic 2.0 §§4–7](https://github.com/npm/cli/blob/4c65cd952bc8627811735bea76b9b110cc4fc80e/LICENSE#L122-L180). Review modification documentation, source conditions and aggregation for the form supplied; ISC alone does not describe that attribution. |
| `compress-commons@7.0.1` · `MIT` | `README.md` line 25 credits logic derived from Apache Commons Compress and OpenJDK 7. Check the exact portions, terms and upstream notices. The credit alone does not identify the applicable license for each portion. |
| `grapheme-splitter@1.0.4` · `MIT` | `tests/GraphemeBreakTest.txt` lines 3–5 credit Unicode, Inc. (2017) and link to its terms. Verify terms if supplying the fixture. |
| `tar-stream@3.3.0` · `MIT` | `headers.js` lines 264–267 identify modified node-tar code. Check the referenced source and carry applicable upstream notices. |
| `@zip.js/zip.js@2.31.0` · `BSD-3-Clause`, `@tootallnate/quickjs-emscripten@0.23.0` · `MIT` | Verify embedded components before redistributing the tools. Inspect the former's `lib/core/streams/zlib-wasm/README.md` and WASM files and the latter's `dist/generated/emscripten-module.WASM_RELEASE_SYNC.js`. |

### Additional notices inside test packages

- `webdriverio@9.33.0` (MIT) includes Christian Johansen's BSD-3-Clause notice in `third_party/fake-timers.js` lines 3–8 and bundled `build/index.js`. Preserve the full notice, conditions and disclaimer.
- `edgedriver@6.3.1`, `basic-ftp@6.2.8` and `query-selector-shadow-dom@1.0.1` declare MIT and identify Apache-2.0 portions. Check Google's `dist/finder.js` header, the adapted Apache Commons Net parsers in `dist/parseListDOS.js` and `dist/parseListUnix.js`, and Eric Bidelman's `src/querySelectorDeep.js` lines 150–151 respectively. Retain the Apache text, credits and change statements and check for applicable upstream `NOTICE` content.
- `bare-path@3.1.3` (Apache-2.0) supplies a `NOTICE` with Holepunch and Joyent/Node MIT content. Carry the whole notice. `@puppeteer/browsers@2.13.2` (Apache-2.0) has Google SPDX headers in `lib/cjs` and `lib/esm` and lacks a standalone license. Supply the Apache text separately.
- `css-select@5.2.2` (BSD-2-Clause) includes Steven Levithan's MIT credit in `lib/attributes.js`. `source-map@0.6.1` (BSD-3-Clause) carries the Closure Compiler notice in `lib/base64-vlq.js`. Preserve the individual BSD-2-Clause file headers for `escodegen@2.1.0`, `esutils@2.0.3` and `estraverse@5.3.0`. The latter also identifies LLVM MIT code in `estraverse.js` lines 53–54.
- `undici@6.29.2` and `undici@7.30.5` (MIT) include a separate `lib/web/fetch/LICENSE` and WebSocket credits. `lru-cache@7.18.3` (ISC) includes a Microsoft MIT notice in `index.d.ts`. Carry these with any redistributed portions.
- `geckodriver@6.1.1` (MIT) shows MPL-2.0 in example output from a separately downloaded driver in `README.md` lines 38–49. `glob@10.5.0` (ISC) identifies CC BY-SA 4.0 for a logo in `README.md` line 866. The logo was absent from the package. Review those assets separately if included.

A complete notice bundle still requires the missing package evidence, resolution of the file-level questions above, and a comparison with the contents of each proposed distribution. The original 105 npm versions, Rust dependencies and platform components are outside this delta.
