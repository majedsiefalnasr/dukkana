# Rust release dependency inventory

This inventory lists the 162 unique registry package versions in the union of the Windows x64 (`x86_64-pc-windows-msvc`) and universal macOS (`x86_64-apple-darwin` and `aarch64-apple-darwin`) release graphs at `45c2995`. The lockfile is unchanged at `a6e3c58`. Each graph used `cargo tree --frozen --target <target> --features tauri/custom-protocol --edges normal,no-proc-macro` with the `src-tauri/Cargo.toml` manifest. The `desktop-e2e` feature was disabled. The local application, build-only dependencies and procedural macros are excluded.

Each row preserves the `package.license` expression declared in the crate's `Cargo.toml`. A package can appear on just one target. This inventory provides no legal clearance and does not establish which code appears in a binary or installer, select a license, or supply the required notices.

| Package                          | Cargo.toml license expression                         |
| -------------------------------- | ----------------------------------------------------- |
| `adler2@2.0.1`                   | `0BSD OR MIT OR Apache-2.0`                           |
| `aho-corasick@1.1.5`             | `Unlicense OR MIT`                                    |
| `alloc-no-stdlib@3.0.0`          | `BSD-3-Clause`                                        |
| `alloc-stdlib@0.3.0`             | `BSD-3-Clause`                                        |
| `anyhow@1.0.105`                 | `MIT OR Apache-2.0`                                   |
| `base64@0.23.1`                  | `MIT OR Apache-2.0`                                   |
| `bitflags@2.13.3`                | `MIT OR Apache-2.0`                                   |
| `block2@0.6.2`                   | `MIT`                                                 |
| `brotli-decompressor@6.4.2`      | `BSD-3-Clause/MIT`                                    |
| `brotli@9.1.6`                   | `BSD-3-Clause AND MIT`                                |
| `bytes@1.12.2`                   | `MIT`                                                 |
| `cfb@0.14.0`                     | `MIT`                                                 |
| `cfg-if@1.0.5`                   | `MIT OR Apache-2.0`                                   |
| `cookie@0.18.4`                  | `MIT OR Apache-2.0`                                   |
| `core-foundation-sys@0.8.7`      | `MIT OR Apache-2.0`                                   |
| `core-foundation@0.10.1`         | `MIT OR Apache-2.0`                                   |
| `core-graphics-types@0.2.0`      | `MIT OR Apache-2.0`                                   |
| `core-graphics@0.25.0`           | `MIT OR Apache-2.0`                                   |
| `crc32fast@1.5.6`                | `MIT OR Apache-2.0`                                   |
| `crossbeam-channel@0.5.17`       | `MIT OR Apache-2.0`                                   |
| `crossbeam-utils@0.8.23`         | `MIT OR Apache-2.0`                                   |
| `ctor@1.0.15`                    | `Apache-2.0 OR MIT`                                   |
| `deranged@0.5.9`                 | `MIT OR Apache-2.0`                                   |
| `dirs-sys@0.5.0`                 | `MIT OR Apache-2.0`                                   |
| `dirs@7.0.0`                     | `MIT OR Apache-2.0`                                   |
| `dispatch2@0.3.1`                | `Zlib OR Apache-2.0 OR MIT`                           |
| `dpi@0.1.2`                      | `Apache-2.0 AND MIT`                                  |
| `dunce@1.0.5`                    | `CC0-1.0 OR MIT-0 OR Apache-2.0`                      |
| `embed_plist@1.2.2`              | `MIT OR Apache-2.0`                                   |
| `equivalent@1.0.3`               | `Apache-2.0 OR MIT`                                   |
| `erased-serde@0.4.12`            | `MIT OR Apache-2.0`                                   |
| `errno@0.3.15`                   | `MIT OR Apache-2.0`                                   |
| `fdeflate@0.3.7`                 | `MIT OR Apache-2.0`                                   |
| `flate2@1.2.0`                   | `MIT OR Apache-2.0`                                   |
| `fnv@1.0.7`                      | `Apache-2.0 / MIT`                                    |
| `foreign-types-shared@0.3.1`     | `MIT/Apache-2.0`                                      |
| `foreign-types@0.5.0`            | `MIT/Apache-2.0`                                      |
| `form_urlencoded@1.2.3`          | `MIT OR Apache-2.0`                                   |
| `gethostname@1.1.0`              | `Apache-2.0`                                          |
| `getrandom@0.3.4`                | `MIT OR Apache-2.0`                                   |
| `glob@0.3.4`                     | `MIT OR Apache-2.0`                                   |
| `hashbrown@0.17.2`               | `MIT OR Apache-2.0`                                   |
| `http@1.6.0`                     | `MIT OR Apache-2.0`                                   |
| `icu_collections@2.4.0`          | `Unicode-3.0`                                         |
| `icu_locale_core@2.4.0`          | `Unicode-3.0`                                         |
| `icu_normalizer@2.4.0`           | `Unicode-3.0`                                         |
| `icu_normalizer_data@2.4.0`      | `Unicode-3.0`                                         |
| `icu_properties@2.4.0`           | `Unicode-3.0`                                         |
| `icu_properties_data@2.4.0`      | `Unicode-3.0`                                         |
| `icu_provider@2.4.0`             | `Unicode-3.0`                                         |
| `idna@1.1.0`                     | `MIT OR Apache-2.0`                                   |
| `idna_adapter@1.2.2`             | `Apache-2.0 OR MIT`                                   |
| `indexmap@2.15.0`                | `Apache-2.0 OR MIT`                                   |
| `infer@0.22.0`                   | `MIT`                                                 |
| `itoa@1.0.19`                    | `MIT OR Apache-2.0`                                   |
| `json-patch@5.0.0`               | `MIT/Apache-2.0`                                      |
| `jsonptr@0.8.2`                  | `MIT OR Apache-2.0`                                   |
| `keyboard-types@0.8.3`           | `MIT OR Apache-2.0`                                   |
| `libc@0.2.192`                   | `MIT OR Apache-2.0`                                   |
| `litemap@0.8.3`                  | `Unicode-3.0`                                         |
| `lock_api@0.4.14`                | `MIT OR Apache-2.0`                                   |
| `log@0.4.35`                     | `MIT OR Apache-2.0`                                   |
| `memchr@2.8.4`                   | `Unlicense OR MIT`                                    |
| `mime@0.3.18`                    | `MIT OR Apache-2.0`                                   |
| `miniz_oxide@0.8.9`              | `MIT OR Zlib OR Apache-2.0`                           |
| `miniz_oxide@0.9.1`              | `MIT OR Zlib OR Apache-2.0`                           |
| `muda@0.22.3`                    | `Apache-2.0 OR MIT`                                   |
| `nix@0.31.4`                     | `MIT`                                                 |
| `num-conv@0.2.2`                 | `MIT OR Apache-2.0`                                   |
| `objc2-app-kit@0.3.2`            | `Zlib OR Apache-2.0 OR MIT`                           |
| `objc2-core-foundation@0.3.2`    | `Zlib OR Apache-2.0 OR MIT`                           |
| `objc2-encode@4.1.0`             | `MIT`                                                 |
| `objc2-exception-helper@0.1.1`   | `Zlib OR Apache-2.0 OR MIT`                           |
| `objc2-foundation@0.3.2`         | `MIT`                                                 |
| `objc2-quartz-core@0.3.2`        | `Zlib OR Apache-2.0 OR MIT`                           |
| `objc2-web-kit@0.3.2`            | `Zlib OR Apache-2.0 OR MIT`                           |
| `objc2@0.6.5`                    | `MIT`                                                 |
| `option-ext@0.2.0`               | `MPL-2.0`                                             |
| `os_info@3.15.0`                 | `MIT`                                                 |
| `parking_lot@0.12.5`             | `MIT OR Apache-2.0`                                   |
| `parking_lot_core@0.9.12`        | `MIT OR Apache-2.0`                                   |
| `percent-encoding@2.3.2`         | `MIT OR Apache-2.0`                                   |
| `phf@0.14.0`                     | `MIT`                                                 |
| `phf_shared@0.14.0`              | `MIT`                                                 |
| `pin-project-lite@0.2.19`        | `Apache-2.0 OR MIT`                                   |
| `plist@1.11.1`                   | `MIT`                                                 |
| `png@0.18.1`                     | `MIT OR Apache-2.0`                                   |
| `potential_utf@0.1.6`            | `Unicode-3.0`                                         |
| `powerfmt@0.2.1`                 | `MIT OR Apache-2.0`                                   |
| `quick-xml@0.43.0`               | `MIT`                                                 |
| `raw-window-handle@0.6.2`        | `MIT OR Apache-2.0 OR Zlib`                           |
| `regex-automata@0.4.19`          | `MIT OR Apache-2.0`                                   |
| `regex-syntax@0.8.12`            | `MIT OR Apache-2.0`                                   |
| `regex@1.13.2`                   | `MIT OR Apache-2.0`                                   |
| `rustix@1.1.7`                   | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| `same-file@1.0.6`                | `Unlicense/MIT`                                       |
| `scopeguard@1.2.0`               | `MIT OR Apache-2.0`                                   |
| `semver@1.0.28`                  | `MIT OR Apache-2.0`                                   |
| `serde-untagged@0.1.9`           | `MIT OR Apache-2.0`                                   |
| `serde@1.0.230`                  | `MIT OR Apache-2.0`                                   |
| `serde_core@1.0.230`             | `MIT OR Apache-2.0`                                   |
| `serde_json@1.0.157`             | `MIT OR Apache-2.0`                                   |
| `serde_spanned@1.1.3`            | `MIT OR Apache-2.0`                                   |
| `serde_with@3.25.0`              | `MIT OR Apache-2.0`                                   |
| `serialize-to-javascript@0.1.2`  | `MIT OR Apache-2.0`                                   |
| `simd-adler32@0.3.10`            | `MIT`                                                 |
| `siphasher@1.0.6`                | `MIT OR Apache-2.0`                                   |
| `smallvec@1.16.7`                | `MIT OR Apache-2.0`                                   |
| `stable_deref_trait@1.2.1`       | `MIT OR Apache-2.0`                                   |
| `sys-locale@0.3.2`               | `MIT OR Apache-2.0`                                   |
| `tao@0.38.0`                     | `Apache-2.0`                                          |
| `tauri-plugin-os@2.4.0`          | `Apache-2.0 OR MIT`                                   |
| `tauri-plugin-store@2.5.1`       | `Apache-2.0 OR MIT`                                   |
| `tauri-runtime-wry@2.14.0`       | `Apache-2.0 OR MIT`                                   |
| `tauri-runtime@2.13.1`           | `Apache-2.0 OR MIT`                                   |
| `tauri-utils@2.11.1`             | `Apache-2.0 OR MIT`                                   |
| `tauri@2.13.1`                   | `Apache-2.0 OR MIT`                                   |
| `thiserror@2.0.27`               | `MIT OR Apache-2.0`                                   |
| `time-core@0.1.9`                | `MIT OR Apache-2.0`                                   |
| `time@0.3.55`                    | `MIT OR Apache-2.0`                                   |
| `tinystr@0.8.5`                  | `Unicode-3.0`                                         |
| `tokio@1.55.1`                   | `MIT`                                                 |
| `toml@1.2.3+spec-1.1.0`          | `MIT OR Apache-2.0`                                   |
| `toml_datetime@1.1.3+spec-1.1.0` | `MIT OR Apache-2.0`                                   |
| `toml_parser@1.1.7+spec-1.1.0`   | `MIT OR Apache-2.0`                                   |
| `toml_writer@1.2.0+spec-1.1.0`   | `MIT OR Apache-2.0`                                   |
| `tracing-core@0.1.37`            | `MIT`                                                 |
| `tracing@0.1.45`                 | `MIT`                                                 |
| `typeid@1.0.3`                   | `MIT OR Apache-2.0`                                   |
| `unicode-segmentation@1.14.0`    | `MIT OR Apache-2.0`                                   |
| `url@2.5.9`                      | `MIT OR Apache-2.0`                                   |
| `urlpattern@0.6.0`               | `MIT`                                                 |
| `utf8_iter@1.1.0`                | `Apache-2.0 OR MIT`                                   |
| `utf_types@1.0.0`                | `Apache-2.0 OR MIT`                                   |
| `uuid@1.30.0`                    | `Apache-2.0 OR MIT`                                   |
| `walkdir@2.5.1`                  | `Unlicense/MIT`                                       |
| `web-time@1.1.0`                 | `MIT OR Apache-2.0`                                   |
| `webview2-com-sys@0.39.1`        | `MIT`                                                 |
| `webview2-com@0.39.1`            | `MIT`                                                 |
| `winapi-util@0.1.11`             | `Unlicense OR MIT`                                    |
| `window-vibrancy@0.8.1`          | `Apache-2.0 OR MIT`                                   |
| `windows-collections@0.3.2`      | `MIT OR Apache-2.0`                                   |
| `windows-core@0.62.2`            | `MIT OR Apache-2.0`                                   |
| `windows-future@0.3.2`           | `MIT OR Apache-2.0`                                   |
| `windows-link@0.101.0`           | `MIT OR Apache-2.0`                                   |
| `windows-link@0.2.1`             | `MIT OR Apache-2.0`                                   |
| `windows-numerics@0.3.1`         | `MIT OR Apache-2.0`                                   |
| `windows-result@0.4.1`           | `MIT OR Apache-2.0`                                   |
| `windows-strings@0.5.1`          | `MIT OR Apache-2.0`                                   |
| `windows-sys@0.101.0`            | `MIT OR Apache-2.0`                                   |
| `windows-sys@0.61.2`             | `MIT OR Apache-2.0`                                   |
| `windows-threading@0.2.1`        | `MIT OR Apache-2.0`                                   |
| `windows-version@0.1.7`          | `MIT OR Apache-2.0`                                   |
| `windows@0.62.2`                 | `MIT OR Apache-2.0`                                   |
| `winnow@1.0.5`                   | `MIT`                                                 |
| `writeable@0.6.4`                | `Unicode-3.0`                                         |
| `wry@0.58.2`                     | `Apache-2.0 OR MIT`                                   |
| `yoke@0.8.4`                     | `Unicode-3.0`                                         |
| `zerofrom@0.1.8`                 | `Unicode-3.0`                                         |
| `zerotrie@0.2.5`                 | `Unicode-3.0`                                         |
| `zerovec@0.11.9`                 | `Unicode-3.0`                                         |
| `zmij@1.0.23`                    | `MIT`                                                 |
