## Product-first governance

Governance serves the product. Justify technical improvements by concrete problem prevention, protection of user data, product correctness, or measurable development acceleration. Defer speculative improvements until an actual need arises. Stop when the agreed acceptance criteria are met and required security and correctness gates pass.

## Agent skills

### Issue tracker

GitHub Issues in `majedsiefalnasr/dukkana`, via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

### Git flow

Git Flow: `main` for releases, `develop` for integration, work on `feature/*`, `bugfix/*`, `release/*`, `hotfix/*`. Never commit directly to `main` or `develop`. See `docs/agents/git-flow.md`.

### Matt workflow

Development follows Matt Pocock's skills in this order: `/setup-matt-pocock-skills` (once), `/grill-with-docs` per milestone, `/to-spec` then `/to-tickets` (vertical slices with blocking edges), `/implement` or `/implement-spec` with `/tdd`, `/code-review` and `/pr`, then `/retro` after each milestone. See `docs/agents/matt-workflow.md` for acceptance evidence, review, delegation, effort tracking and milestone closeout. For local native tests, toolchain setup and CI reproduction, see `docs/agents/local-verification.md`.

### Code quality and performance

- Name values and functions by intent; keep functions focused and side effects at boundaries. Prefer explicit types (`unknown` over `any`), avoid one-use abstractions, and deduplicate only repeated behavior with the same meaning. Keep UI rendering separate from persistence and native calls, validate data at those boundaries, handle failures explicitly, and remove unused code introduced by the change. Explain narrow lint or type suppressions at the call site.
- Run `pnpm format`, then `pnpm format:check`. The formatter covers first-party files supported by Prettier. When editing a file listed in `scripts/format-baseline.json`, remove its entry after formatting. Never add new exceptions. CI enforces that the baseline only loses entries.
- For UI and script changes, run `pnpm lint`, `pnpm typecheck` and `pnpm test:affected` (append the base ref for committed changes). `pnpm test` runs all unit tests. For Rust changes, run `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`; the selected Windows CI build runs Clippy with warnings denied. See [ADR 0004](docs/adr/0004-desktop-ci-and-measurement.md) for CI scope.
- Keep blocking work off the render path. Animate `transform` and `opacity` and honor reduced motion. For performance changes, compare the same scenario on the same device using the [measurement contract](docs/measurement-contract.md). Keep startup, memory and motion data informational until a reproducible baseline and rationale support a gate.

### Milestone and ticket workflow

- **Grill first.** Before starting any milestone, run `/grill-with-docs`. Record the agreed outcome in the milestone tracking issue; follow `/to-spec` and `/to-tickets`. GitHub Issues own work documentation; repository docs own durable knowledge and use subject-based filenames without milestone identifiers. Follow the documentation ownership and closeout rules in [Matt workflow](docs/agents/matt-workflow.md).
- **Integration branch.** Before a milestone or spec starts, run `git fetch origin`, check `git status` and the current branch, then cut the integration branch from the latest base: `git switch -c feature/<milestone-slug> --no-track origin/develop`. Never work directly on `develop` or `main`.
- **Branch protection.** `main` and `develop` require pull requests and passing required CI checks. Use merge commits; direct pushes, squash merges, and rebase merges are disallowed. Configure protection only after the required CI checks exist.
- **Ticket worktree.** For each ticket, create a worktree and branch from the integration branch: `git worktree add --no-track -b type/<ticket-id>-<short-kebab-description> <path> feature/<milestone-slug>`. Ticket ID is the GitHub issue number. Keep ticket work out of the integration worktree.
- **Push explicitly.** Create branches with `--no-track`. The first push uses an explicit refspec: `git push -u origin <branch>:<branch>`. Do not rely on `push.default` to pick the destination. A branch that tracks `origin/develop` pushes straight to `develop`; this happened once and was fixed with PR #2.
- **Ticket PRs.** Each ticket PR targets its integration branch. The title follows Conventional Commits and includes the ticket number, for example `feat(cashier): add line totals (#12)`.
- **Integration PR.** The integration branch merges into `develop` as one PR, only after all its tickets are merged and checks are green. When `develop` moves, merge `develop` into the integration branch. Do not rebase shared branches.
- **Merge style.** Use merge commits. Do not squash or rebase-merge.
- **Cleanup.** After a ticket PR merges, remove its worktree and delete its local branch with `git branch -d`. Never use `-D` without explicit approval.
