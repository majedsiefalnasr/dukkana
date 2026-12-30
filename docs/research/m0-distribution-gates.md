# M0 #12: Windows distribution and private reporting

2026-12-30 · Source snapshot `35a3df0` · [Dependency review](../m0-dependency-review.md) · [ADR 0003](../adr/0003-license-and-service-boundary.md)

**Neither gate is cleared.** The retained [`windows-x64` CI artifact](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221) from `d1fa037` contains the release executable and NSIS installer; its seven-day retention means it may expire, so the local executable SHA-256 is `828f56fa9a87bf060dd396b5a0f94f4de84701b18f16b38c4a1279c7ea5e2f22` and the installer SHA-256 is `e556868290eb81ef422fb069235a3fc4cd7188f91bfdaf3c016d7455b2f550f7`. Without running the executable, case-insensitive `objdump -p` inspection showed seven dynamic UCRT API imports and no VCRUNTIME DLL import; this is consistent with the configured runtime but does not prove every static linker input's license. `bsdtar -tf` could not inspect the NSIS self-extracting installer, so its exact embedded payloads and notices remain unverified. The public reporting form returned 404 and the API did not provide an enabled boolean. This is not legal advice or approval to publish.

## WebView2 loader: exact binary, unverified source

[`webview2-com-sys` 0.39.1](https://static.crates.io/crates/webview2-com-sys/webview2-com-sys-0.39.1.crate) declares MIT and links `WebView2LoaderStatic` on MSVC (`src/lib.rs`). Its `x64/WebView2LoaderStatic.lib` is byte-identical to `build/native/x64/WebView2LoaderStatic.lib` in [Microsoft.Web.WebView2 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47), SHA-256 `89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`.

- The [NuGet archive](https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.3800.47/microsoft.web.webview2.1.0.3800.47.nupkg) designates `LICENSE.txt`. Microsoft permits modified or unmodified redistribution. Retain its copyright, conditions and disclaimer in source; reproduce them in binary distribution documentation or accompanying materials. No endorsement using Microsoft or contributor names without prior written permission. This BSD-style text does not require a source offer.
- Carry `NOTICE.txt` too. It names Antlr3.Runtime and StringTemplate4 and offers **certain** open source through [Microsoft](https://3rdpartysource.microsoft.com) or by mail for US$5. It does not identify the loader as covered. Neither archive contained its implementation. The [catalog](https://opensource.microsoft.com/3pc/downloads?page=0&size=25&q=WebView2LoaderStatic) returned `total: 0` for `q=WebView2LoaderStatic`, `WebView2` and `1.0.3800.47`. That does not prove source is unavailable. Obtain matching source or resolve the [AGPL §§1, 6](../../LICENSE) System Library/Corresponding Source question before distribution.

## Windows runtime and installer

[App config](../../src-tauri/tauri.conf.json) selects NSIS without overriding [Tauri CLI 2.13.1 defaults](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-utils/src/config.rs). The [Windows job](https://github.com/majedsiefalnasr/dukkana/actions/runs/52673016221/job/163008583126) downloaded NSIS 3.13 and `nsis_tauri_utils` 0.6.1 on a [VS Enterprise 2026 image](https://github.com/actions/runner-images/blob/win25-vs2026/20261213.340/images/windows/Windows2025-VS2026-Readme.md).

**MSVC.** With `staticVCRuntime: true`, [tauri-build](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-build/src/lib.rs) calls [static_vcruntime 3.0.0](https://static.crates.io/crates/static_vcruntime/static_vcruntime-3.0.0.crate). Its defaults mean static startup (`libcmt.lib`) and VCRuntime (`libvcruntime.lib`), but **dynamic** UCRT (`ucrt.lib` imports `ucrtbase.dll`), per [Microsoft's CRT table](https://learn.microsoft.com/en-us/cpp/c-runtime-library/crt-library-features?view=msvc-170). [Static code](https://learn.microsoft.com/en-us/cpp/windows/deployment-in-visual-cpp?view=msvc-170) needs no separate DLL and requires rebuilding to update.

[VS 2026 terms, Distributable Code](https://visualstudio.microsoft.com/vs2026-ga-pro-enterprise/) condition listed object-code distribution on significant functionality, protective downstream terms and indemnity; preserve notices and observe source-license restrictions. The [REDIST list](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution#visual-c-runtime-files) covers unmodified redistributables, excludes specified debug folders and does not name those static inputs. It establishes neither a source grant nor the exact notice treatment for the linked code. Verify actual linker inputs, applicable toolchain terms and AGPL exclusions.

**NSIS.** The [template](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi) uses Modern UI 2, Tauri's plugin and, by default, solid LZMA. Inspect the shipped stubs/plugins against these separate terms:

- [NSIS 3.13](https://github.com/nsis-dev/nsis/blob/v313/COPYING) generally uses zlib/libpng (retain source notices, mark alterations, do not misrepresent origin). Its [LZMA decoder](https://github.com/nsis-dev/nsis/blob/v313/Source/7zip/LZMADecode.c) uses CPL 1.0. CPL §3 terms would otherwise require contributor warranty/liability disclaimers, attribution of differing terms and instructions for obtaining covered source from that contributor. However, NSIS `COPYING` has a specific [LZMA linking exception](https://github.com/nsis-dev/nsis/blob/v313/COPYING#L141-L144): authors permit static or dynamic linking to the LZMA module without subjecting the linked code to CPL; modifications or additions to LZMA module files remain subject to CPL. Inspect the shipped stub/module and any modifications against that exception; do not imply Dukkana's linked code is CPL-covered by default.
- In the [NSIS archive](https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.13/nsis-3.13.zip), `Docs/Modern UI 2/License.txt` protects its notice in **any** distribution; `Docs/NSISdl/License.txt` specifies **source** distributions. The [Tauri plugin](https://github.com/tauri-apps/nsis-tauri-utils/tree/nsis_tauri_utils-v0.6.1) offers MIT or Apache-2.0; retain the chosen license's notices.
- In the [NSIS archive](https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.13/nsis-3.13.zip), `Docs/Modern UI 2/License.txt` protects its notice in **any** distribution; `Docs/NSISdl/License.txt` specifies **source** distributions. The [Tauri plugin](https://github.com/tauri-apps/nsis-tauri-utils/tree/nsis_tauri_utils-v0.6.1) offers MIT or Apache-2.0; retain the chosen license's notices.

**Evergreen Runtime, not the SDK loader.** The [NSIS download branch](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle/windows/nsis/includes/webview2.nsh) fetches Microsoft's bootstrapper when the Runtime is missing on a fresh install, rather than embedding it. [Microsoft's deployment guide](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) distinguishes these modes. The [current Evergreen terms](https://developer.microsoft.com/microsoft-edge/api/eula/webview2?locale=en-us) (`evergreenHtml`, §§1–4, 9) are not a version pin. For redistribution they require direct Microsoft acquisition, significant functionality, protective terms and indemnity; they restrict source relicensing and sharing download sites/shortcuts. Check third-party notices and the applicability of that restriction to this flow. Disclose SmartScreen data collection unless disabled and automatic updates for Windows 7/8.1 users where applicable.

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

gh api repos/majedsiefalnasr/dukkana --jq '[.visibility,.permissions.admin]' # ["private",true]
gh api repos/majedsiefalnasr/dukkana/private-vulnerability-reporting # HTTP 404
curl -sSL -o /dev/null -w '%{http_code}\n' https://github.com/majedsiefalnasr/dukkana/security/advisories/new # 404
```
