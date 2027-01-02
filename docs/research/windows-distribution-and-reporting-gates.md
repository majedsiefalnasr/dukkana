# M0 #12: Windows distribution and private reporting

2026-12-30 · Dependency evidence `35a3df0`; inspected app artifact `d1fa037` · [Dependency review](../dependency-and-asset-review.md) · [ADR 0003](../adr/0003-license-and-service-boundary.md)

**Neither gate is cleared.** The retained [`windows-x64` CI artifact](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221) from `d1fa037` contains the release executable and NSIS installer; its seven-day retention means it may expire, so the local executable SHA-256 is `828f56fa9a87bf060dd396b5a0f94f4de84701b18f16b38c4a1279c7ea5e2f22` and the installer SHA-256 is `e556868290eb81ef422fb069235a3fc4cd7188f91bfdaf3c016d7455b2f550f7`. Without running the executable, case-insensitive `objdump -p` inspection showed seven dynamic UCRT API imports and no VCRUNTIME DLL import; this is consistent with the configured runtime but does not prove every static linker input's license. `bsdtar -tf` could not inspect the NSIS self-extracting installer. A separate [read-only comparison of the solid stream](#inspected-nsis-payload) identified the app, six plugin DLLs, wizard bitmap and uninstaller data in that build. It does not establish notice delivery or identify every linked component. The public reporting form returned 404 and the API did not provide an enabled boolean. This is not legal advice or approval to publish.

## WebView2 loader: exact binary, unverified source

[`webview2-com-sys` 0.39.1](https://static.crates.io/crates/webview2-com-sys/webview2-com-sys-0.39.1.crate) declares MIT and links `WebView2LoaderStatic` on MSVC (`src/lib.rs`). Its `x64/WebView2LoaderStatic.lib` is byte-identical to `build/native/x64/WebView2LoaderStatic.lib` in [Microsoft.Web.WebView2 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47), SHA-256 `89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`.

- The [NuGet archive](https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.3800.47/microsoft.web.webview2.1.0.3800.47.nupkg) designates `LICENSE.txt`. Microsoft permits modified or unmodified redistribution. Retain its copyright, conditions and disclaimer in source; reproduce them in binary distribution documentation or accompanying materials. No endorsement using Microsoft or contributor names without prior written permission. This BSD-style text does not require a source offer.
- Carry `NOTICE.txt` too. It names Antlr3.Runtime and StringTemplate4 and offers **certain** open source through [Microsoft](https://3rdpartysource.microsoft.com) or by mail for US$5. It does not identify the loader as covered. Neither archive contained its implementation. The [catalog](https://opensource.microsoft.com/3pc/downloads?page=0&size=25&q=WebView2LoaderStatic) returned `total: 0` for `q=WebView2LoaderStatic`, `WebView2` and `1.0.3800.47`. That does not prove source is unavailable. Obtain matching source or resolve the [AGPL §§1, 6](../../LICENSE) System Library/Corresponding Source question before distribution.

## Windows runtime and installer

[App config](../../src-tauri/tauri.conf.json) selects NSIS without overriding [Tauri CLI 2.13.1 defaults](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-utils/src/config.rs). The [Windows job](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221/job/163008583126) downloaded NSIS 3.13 and `nsis_tauri_utils` 0.6.1 on a [VS Enterprise 2026 image](https://github.com/actions/runner-images/blob/win25-vs2026/20261213.340/images/windows/Windows2025-VS2026-Readme.md).

**MSVC.** The lock-verified `tauri-utils` 2.11.1 and `tauri-build` 2.8.1 archives pin Tauri commit `e8a798648533627cda58889c09ec970a47e56dc8`. Two independent defaults matter:

- [`staticVCRuntime: true`](https://github.com/tauri-apps/tauri/blob/e8a798648533627cda58889c09ec970a47e56dc8/crates/tauri-utils/src/config.rs#L4504-L4518) leads [tauri-build](https://github.com/tauri-apps/tauri/blob/e8a798648533627cda58889c09ec970a47e56dc8/crates/tauri-build/src/lib.rs#L928-L963) to call [static_vcruntime 3.0.0](https://static.crates.io/crates/static_vcruntime/static_vcruntime-3.0.0.crate) absent an override. Its archive SHA-256 is `ff7589a1859b09232522bb9edf076ca7fcf14ded96685d3fa629db73023ffbb7`. The [pinned helper](https://github.com/ChrisDenton/static_vcruntime/blob/93a57e8d7441031ca685341cb7210f9b9b03e3b6/src/lib.rs#L99-L116) requests `/DEFAULTLIB` for `libcmt.lib` (startup), `libvcruntime.lib` (static VCRuntime) and `ucrt.lib` (**dynamic** UCRT), per [Microsoft's CRT table](https://learn.microsoft.com/en-us/cpp/c-runtime-library/crt-library-features?view=msvc-170). [Static code](https://learn.microsoft.com/en-us/cpp/windows/deployment-in-visual-cpp?view=msvc-170) requires rebuilding to update. The helper's own `MIT OR Apache-2.0 OR Zlib` declaration is not a license for Microsoft's libraries.
- [`bundleVCRuntime: false`](https://github.com/tauri-apps/tauri/blob/e8a798648533627cda58889c09ec970a47e56dc8/crates/tauri-utils/src/config.rs#L1389-L1412) controls [adding redistributable DLLs to NSIS](https://github.com/tauri-apps/tauri/blob/e8a798648533627cda58889c09ec970a47e56dc8/crates/tauri-bundler/src/bundle/windows/nsis/mod.rs#L914-L923), not the static linker inputs. No separate VC runtime DLL was found among the records below. Neither this nor the PE import table identifies the actual `.lib` versions or archive members selected by the linker.

The [VS 2026 Enterprise/Professional terms](https://visualstudio.microsoft.com/vs2026-ga-pro-enterprise/) ([English DOCX](https://visualstudio.microsoft.com/wp-content/uploads/2026/07/Visual_Studio_2026-License-Enterprise_Professional_ENU-2-1.docx), SHA-256 `dd2ab92a7c2bb90dd509e16572707a34b13bc0bc09b9199d115f25594ac39053`) condition distribution of listed object code on significant functionality, protective downstream terms and indemnity subject to exceptions. The “Excluded License” restriction addresses Distributable Code **source**. The [REDIST list](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution#visual-c-runtime-files) covers unmodified redistributables, excludes specified debug folders and does not name those static inputs. It establishes neither a source grant nor the exact notice treatment for the linked code. Obtain the release linker log or map and toolset versions; verify applicable terms and AGPL exclusions.

**NSIS.** The [template](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi) uses Modern UI 2, Tauri's plugin and, by default, solid LZMA. Inspect the shipped stubs/plugins against these separate terms:

- [NSIS 3.13](https://github.com/nsis-dev/nsis/blob/v313/COPYING) generally uses zlib/libpng (retain source notices, mark alterations, do not misrepresent origin). Its [LZMA decoder](https://github.com/nsis-dev/nsis/blob/v313/Source/7zip/LZMADecode.c) uses CPL 1.0. CPL §3 terms would otherwise require contributor warranty/liability disclaimers, attribution of differing terms and instructions for obtaining covered source from that contributor. However, NSIS `COPYING` has a specific [LZMA linking exception](https://github.com/nsis-dev/nsis/blob/v313/COPYING#L141-L144): authors permit static or dynamic linking to the LZMA module without subjecting the linked code to CPL; modifications or additions to LZMA module files remain subject to CPL. Inspect the shipped stub/module and any modifications against that exception; do not imply Dukkana's linked code is CPL-covered by default.
- In the [NSIS archive](https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.13/nsis-3.13.zip), `Docs/Modern UI 2/License.txt` protects its notice in **any** distribution; `Docs/NSISdl/License.txt` specifies **source** distributions. The [Tauri plugin](https://github.com/tauri-apps/nsis-tauri-utils/tree/nsis_tauri_utils-v0.6.1) offers MIT or Apache-2.0; retain the chosen license's notices.

**Evergreen Runtime, not the SDK loader.** The [NSIS download branch](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle/windows/nsis/includes/webview2.nsh) fetches Microsoft's bootstrapper when the Runtime is missing on a fresh install, rather than embedding it. [Microsoft's deployment guide](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) distinguishes these modes. The [current Evergreen terms](https://developer.microsoft.com/microsoft-edge/api/eula/webview2?locale=en-us) (`evergreenHtml`, §§1–4, 9) are not a version pin. For redistribution they require direct Microsoft acquisition, significant functionality, protective terms and indemnity; they restrict source relicensing and sharing download sites/shortcuts. Check third-party notices and the applicability of that restriction to this flow. Disclose SmartScreen data collection unless disabled and automatic updates for Windows 7/8.1 users where applicable.

### Retained Windows source notices

These are archive bytes, not reconstructed license texts. Preserve CRLF, whitespace and the single-byte `©` in Modern UI 2. The two plugin texts record alternatives, not a license election.

- Microsoft.Web.WebView2 1.0.3800.47 [NuGet archive](https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.3800.47/microsoft.web.webview2.1.0.3800.47.nupkg): SHA-256 `56c9f26bdd07916a2d1949fb58a5c7e434dfa1173577dca879206050c4e718db`. The loader match above is for the SDK, not the Evergreen Runtime.
- NSIS 3.13 [ZIP](https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.13/nsis-3.13.zip): SHA-256 `ba63dffc4410ee89193e1cb5a41989991bd77c61068da17e3156d136b7b0b3d8`. The ZIP's SHA-1 and the following plugin ZIP's SHA-256 match [Tauri's download pins](https://github.com/tauri-apps/tauri/blob/e8a798648533627cda58889c09ec970a47e56dc8/crates/tauri-bundler/src/bundle/windows/nsis/mod.rs#L122-L149).
- nsis_tauri_utils 0.6.1 [ZIP](https://github.com/tauri-apps/nsis-tauri-utils/releases/download/nsis_tauri_utils-v0.6.1/nsis_tauri_utils.zip): SHA-256 `83aede92017ac290a7f2bd606b01950cab2c0e88093d5f2dc9d2ae83bd94db96`. Both plugin license files and NSIS `COPYING` match their [plugin](https://github.com/tauri-apps/nsis-tauri-utils/tree/0e7fc3e4bb8abef88a58c2f8a0644c75bf4334ab) and [NSIS](https://github.com/nsis-dev/nsis/blob/a4ba28e60bd9e7c271cd2bfc1558889ce3355653/COPYING) sources after CRLF-to-LF comparison only; the retained files are unmodified.

| Archive member → source-tree copy                                                                             | SHA-256 of member                                                  |
| ------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| SDK [`LICENSE.txt`](../third-party-licenses/windows/Microsoft.Web.WebView2-1.0.3800.47-LICENSE.txt)           | `0af8f1b807512aae39c2ac1aa4d0cae65cabecb6fd554b8439a5162a0d6eca55` |
| SDK [`NOTICE.txt`](../third-party-licenses/windows/Microsoft.Web.WebView2-1.0.3800.47-NOTICE.txt)             | `106423785c5b7eba0a8e61d1837f2132e9c828e20ad530f565d981c1df60dd90` |
| [`nsis-3.13/COPYING`](../third-party-licenses/windows/nsis-3.13-COPYING)                                      | `388357c1215ff403c5ebde3a5ecd273e68f8b79a579996775245d1ee65442aba` |
| [`nsis-3.13/Docs/Modern UI 2/License.txt`](../third-party-licenses/windows/nsis-3.13-Modern-UI-2-License.txt) | `36608f72902ac188e45eab9bf6f673df72dd76f871f61d0c6d60592dfc15461c` |
| [`nsis-3.13/Docs/NSISdl/License.txt`](../third-party-licenses/windows/nsis-3.13-NSISdl-License.txt)           | `326e587f36ca58e14bd09cca153f9e69f1c5ed701189aa47d2d0627af7e16280` |
| Plugin [`LICENSE_MIT`](../third-party-licenses/windows/nsis_tauri_utils-0.6.1-LICENSE_MIT)                    | `29ac80422dbee6104256b5ce1d45950511fc2a17536f230936daf4c6ac05be39` |
| Plugin [`LICENSE_APACHE-2.0`](../third-party-licenses/windows/nsis_tauri_utils-0.6.1-LICENSE_APACHE-2.0)      | `eb3d7b5485466acbd81f2b496f595ab637d2792e268206b27d99e793bdb67549` |

### Inspected NSIS payload

Only the [`windows-x64` artifact from run 52673016221](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221) at `d1fa037` was compared (ZIP SHA-256 `1bc7e9127d6aa9a63630872e9f30299a7c69672ad495a131cdf2bf4fd7fb0b6e`). The installer is x86 even though the application is x64. Its raw PE `.text` section (offset 1,024, length 26,624) matches `nsis-3.13/Stubs/lzma_solid-x86-unicode`'s `.text`, SHA-256 `d87ff7d8bd1e93a341b9858454df95bf3dde0f6f92702c668de2425ac69eea7c`. This compares code sections, not whole stubs or build provenance.

To reproduce without executing the installer, read its [28-byte NSIS header](https://github.com/nsis-dev/nsis/blob/a4ba28e60bd9e7c271cd2bfc1558889ce3355653/Source/exehead/fileform.h#L218-L246) at byte 52,736. After the five LZMA property bytes (`5d 00 00 80 00`), decode raw LZMA1 up to the final four CRC bytes (8 MiB dictionary, `lc=3`, `lp=0`, `pb=2`). Split the 9,836,112 decoded bytes into [little-endian 32-bit length-prefixed records](https://github.com/nsis-dev/nsis/blob/a4ba28e60bd9e7c271cd2bfc1558889ce3355653/Source/exehead/fileform.c#L553-L592). The 11 records account for the full stream:

- A 76,226-byte header, six DLLs and `Contrib/Graphics/Wizard/win.bmp` (26,494 bytes). The bitmap and `System.dll`, `nsDialogs.dll`, `StartMenu.dll`, `LangDLL.dll` and `NSISdl.dll` match the NSIS ZIP byte-for-byte. `nsis_tauri_utils.dll` matches the plugin ZIP. All DLLs match `Plugins/x86-unicode/` in their respective releases. The [template](https://github.com/tauri-apps/tauri/blob/e8a798648533627cda58889c09ec970a47e56dc8/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi#L12-L27) includes `MUI2.nsh`; Modern UI 2 is not a separate DLL in this list.
- The 9,611,264-byte app record (SHA-256 `b8d99e910e0ef5f70116ac648bb71fd01ea6b21c38482d5e052f83de926e76e5`) differs from the standalone CI executable only at zero-based offsets 7,227,130–7,227,132: `__TAURI_BUNDLE_TYPE_VAR_UNK` becomes `__TAURI_BUNDLE_TYPE_VAR_NSS`, matching [Tauri's NSIS patch](https://github.com/tauri-apps/tauri/blob/e8a798648533627cda58889c09ec970a47e56dc8/crates/tauri-bundler/src/bundle.rs#L42-L78).
- A 13,956-byte [uninstaller icon patch](https://github.com/nsis-dev/nsis/blob/a4ba28e60bd9e7c271cd2bfc1558889ce3355653/Source/exehead/exec.c#L1598-L1612) (eight size/offset/data entries plus zero terminator) and a 28,256-byte uninstaller stream (flag `1`). Repeating the decode at its offset zero yields a 30,670-byte header and the same `System.dll`, `LangDLL.dll` and `nsis_tauri_utils.dll` bytes.

No standalone notice file or WebView2 bootstrapper appeared in those records. This does not inspect all embedded resources, generated code, installer behavior or subsequent downloads. Recheck the final release and notice delivery independently.

## Two locked Rust packages

- [matchit 0.8.4](https://static.crates.io/crates/matchit/matchit-0.8.4.crate): `MIT AND BSD-3-Clause`. Retain both `LICENSE` (Ibraheem Ahmed) and `LICENSE.httprouter` (Julien Schmidt), including the latter's binary notice and non-endorsement conditions. Byte-identical package copies are in [the source-tree notice files](../third-party-licenses/matchit-0.8.4-MIT.txt) and [the BSD-3-Clause text](../third-party-licenses/matchit-0.8.4-BSD-3-Clause.txt).
- [serde_urlencoded 0.7.1](https://static.crates.io/crates/serde_urlencoded/serde_urlencoded-0.7.1.crate): literal `MIT/Apache-2.0` in both manifests. `README.md` explicitly says “either” and “at your option”; both `LICENSE-MIT` and `LICENSE-APACHE` are copied into [source-tree notice files](../third-party-licenses/serde_urlencoded-0.7.1-MIT.txt) and [the Apache-2.0 text](../third-party-licenses/serde_urlencoded-0.7.1-Apache-2.0.txt), without electing one. These copies do not establish inclusion in a binary distribution.

## Private vulnerability reporting

[GitHub documents this for public repositories](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository): Settings → Advanced Security → Private vulnerability reporting → Enable. Verify **Report a vulnerability** on Advisories and [GET status](https://docs.github.com/en/rest/repos/repos#check-if-private-vulnerability-reporting-is-enabled-for-a-repository) returning `200` with `enabled: true`. The private repo returned no boolean; `404` does not establish `enabled: false`. Keep the collaborator route in [SECURITY.md](../../SECURITY.md); do not rely on the form or change visibility to test it.

## Reproduction

From the repo root with the locked Cargo archives cached (no extraction):

```sh
python3 -I - <<'PY'
import hashlib, io, pathlib, tarfile, urllib.request, zipfile, re
lock = pathlib.Path('src-tauri/Cargo.lock').read_text()
for k in ['matchit-0.8.4', 'serde_urlencoded-0.7.1', 'webview2-com-sys-0.39.1']:
    name, v = k.rsplit('-', 1)
    f = next((pathlib.Path.home()/'.cargo/registry/cache').glob('*/'+k+'.crate'))
    block = lock.split(f'name = "{name}"\nversion = "{v}"')[1].split('[[package]]')[0]
    assert hashlib.sha256(f.read_bytes()).hexdigest() in block
    with tarfile.open(f) as t:
        read = lambda path: t.extractfile(k+'/'+path).read()
        print(k, re.search(rb'(?m)^license = .*', read('Cargo.toml'))[0],
              [n for n in t.getnames() if '/LICENSE' in n or '/NOTICE' in n])
        if k.startswith('webview2'): lib = read('x64/WebView2LoaderStatic.lib')
url = 'https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.3800.47/microsoft.web.webview2.1.0.3800.47.nupkg'
z = zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(url).read()))
print(lib == z.read('build/native/x64/WebView2LoaderStatic.lib'), hashlib.sha256(lib).hexdigest())
PY
# All three checksums passed; True and the loader hash above.
# From the Windows artifact downloaded from run 52673016221 (head d1fa037):
objdump -p <artifact-dir>/src-tauri/target/x86_64-pc-windows-msvc/release/dukkana.exe | rg -i 'DLL Name:.*(api-ms-win-crt|vcruntime)'
# Output included seven api-ms-win-crt-* imports and no VCRUNTIME DLL import.
shasum -a 256 <artifact-dir>/src-tauri/target/x86_64-pc-windows-msvc/release/dukkana.exe <artifact-dir>/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/Dukkana_0.1.0_x64-setup.exe
# 828f56fa9a87bf060dd396b5a0f94f4de84701b18f16b38c4a1279c7ea5e2f22  dukkana.exe
# e556868290eb81ef422fb069235a3fc4cd7188f91bfdaf3c016d7455b2f550f7  Dukkana_0.1.0_x64-setup.exe
bsdtar -tf <artifact-dir>/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/Dukkana_0.1.0_x64-setup.exe
# Error opening archive: Unrecognized archive format

# Historical pre-publication output (before the repo became public on 2026-12-30):
gh api repos/majedsiefalnasr/dukkana --jq '[.visibility,.permissions.admin]' # ["private",true]
gh api repos/majedsiefalnasr/dukkana/private-vulnerability-reporting # HTTP 404
curl -sSL -o /dev/null -w '%{http_code}\n' https://github.com/majedsiefalnasr/dukkana/security/advisories/new # 404
```
