# Local verification

Use synthetic data and isolated test directories. `AGENTS.md` defines the routine quality checks; `package.json` defines the UI commands. The [README](../../README.md) covers native build, packaging and desktop E2E commands.

## Native Rust tests

- Use the toolchain pinned in `rust-toolchain.toml` (also selected by [desktop CI](../../.github/workflows/desktop.yml)). If the shell resolves another compiler, select the pinned toolchain before testing. Verify `rustc --version` and `cargo --version`.
- Provision authenticated native `age` and `age-keygen` together into a new directory: `node scripts/provision-age.mjs provision /path/to/new-age-directory`. Install the pinned Go version documented in the README first. Use the resulting absolute `age/age` path (`age/age.exe` on Windows) as `DUKKANA_VERIFIED_AGE` for native tests. Do not reuse an executable of unknown provenance.
- Use `cargo test --manifest-path src-tauri/Cargo.toml --locked <test-filter>` for the affected native tests and `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked -- -D warnings` for Rust lint. Use the full suite at integration review. On macOS, success cannot verify Windows-specific branches.
- On Windows, follow the Strawberry Perl setup in desktop CI for bundled SQLCipher/OpenSSL builds. Git Bash may require explicitly prepending `/c/Strawberry/perl/bin` to PATH.
- Reproduce portable Backup export/import and interruption probes using the environment variables and exact test selectors in desktop CI. Some ignored probes require a parent test or fixture directory; running them indiscriminately is not a valid suite. Confirm a filtered test actually ran.

## Troubleshooting and evidence

- If the local RTK wrapper terminates `pnpm lint` with exit 254, use `rtk bypass pnpm lint` to run the same lint command and report its real result. Do not relax warnings or replace the check with a no-op.
- If native E2E fails at window minimization locally, preserve the assertion and record the failure separately from hosted CI evidence. Do not claim local E2E success based on CI alone.
- For long soaks, run from a persistent terminal or tracked background process, retaining the command, exit status and output outside the worktree. If interrupted, record the incomplete run and repeat the required duration rather than counting partial evidence.
- Record the platform, build mode, tested commit, scenario, and any ignored or unrun checks in acceptance evidence. See the [measurement contract](../measurement-contract.md) for comparable performance scenarios.
