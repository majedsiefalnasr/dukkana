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

Development follows Matt Pocock's skills in this order: `/setup-matt-pocock-skills` (once), `/grill-with-docs` per milestone, `/to-spec` then `/to-tickets` (vertical slices with blocking edges), `/implement` or `/implement-spec` with `/tdd`, `/code-review` and `/pr`, then `/retro` after each milestone. See `docs/agents/matt-workflow.md`.

### Milestone and ticket workflow

- **Grill first.** Before starting any milestone, run `/grill-with-docs`. Record the outcome (scope, decisions, acceptance criteria) in GitHub Issues: a tracking issue for the milestone and one issue per ticket. Do not leave the decisions only in chat or in local files.
- **Integration branch.** Before a milestone or spec starts, run `git fetch origin`, check `git status` and the current branch, then cut the integration branch from the latest base: `git switch -c feature/<milestone-slug> --no-track origin/develop`. Never work directly on `develop` or `main`.
- **Branch protection.** `main` and `develop` require pull requests and passing required CI checks. Use merge commits; direct pushes, squash merges, and rebase merges are disallowed. Configure protection only after the required CI checks exist.
- **Ticket worktree.** For each ticket, create a worktree and branch from the integration branch: `git worktree add --no-track -b type/<ticket-id>-<short-kebab-description> <path> feature/<milestone-slug>`. Ticket ID is the GitHub issue number. Keep ticket work out of the integration worktree.
- **Push explicitly.** Create branches with `--no-track`. The first push uses an explicit refspec: `git push -u origin <branch>:<branch>`. Do not rely on `push.default` to pick the destination. A branch that tracks `origin/develop` pushes straight to `develop`; this happened once and was fixed with PR #2.
- **Ticket PRs.** Each ticket PR targets its integration branch. The title follows Conventional Commits and includes the ticket number, for example `feat(cashier): add line totals (#12)`.
- **Integration PR.** The integration branch merges into `develop` as one PR, only after all its tickets are merged and checks are green. When `develop` moves, merge `develop` into the integration branch. Do not rebase shared branches.
- **Merge style.** Use merge commits. Do not squash or rebase-merge.
- **Cleanup.** After a ticket PR merges, remove its worktree and delete its local branch with `git branch -d`. Never use `-D` without explicit approval.
