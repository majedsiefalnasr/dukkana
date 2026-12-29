# Git Flow

The project follows Git Flow. All new work starts from `develop`. Nothing is committed directly to `main` or `develop`.

## Branches

| Branch | Purpose | Branched from | Merged into |
|---|---|---|---|
| `main` | Published releases only; each release has a tag | - | - |
| `develop` | Integration: the latest approved work, waiting for the next release | - | - |
| `feature/<ticket>-<slug>` | A new feature or stage | `develop` | `develop` |
| `bugfix/<ticket>-<slug>` | A fix for a defect in `develop` | `develop` | `develop` |
| `release/<version>` | Release preparation (stabilization, small fixes, full testing) | `develop` | `main`, then `develop` |
| `hotfix/<version>-<slug>` | An urgent fix to a published release | `main` | `main`, then `develop` |

- Examples: `feature/12-m0-foundation`, `feature/m3-ticket-stages`, `bugfix/31-login-lockout`, `release/1.0.0`, `hotfix/1.0.1-otp-crash`.
- Each milestone in `docs/PLAN.md` is split into smaller features, and each feature gets its own branch.

## Before starting a new branch

1. `git fetch origin`
2. `git switch develop && git pull --ff-only`
3. `git switch -c feature/<ticket>-<slug>`

If the working tree has uncommitted changes that are not ours, or `develop` cannot fast-forward, stop and ask before any stash, merge, or reset.

## Pull Requests

- `feature/*` and `bugfix/*` open a PR into `develop`.
- `release/*` and `hotfix/*` open a PR into `main`. After that merge, `main` is also merged back into `develop`.
- The PR must end with the co-draft footer defined in `CLAUDE.md`. Open PRs with `/pr`.
- Merge with a merge commit. Do not squash or rebase-merge. The branch is deleted after merging.

## Commits

- Conventional Commits: `type(scope): imperative summary`, 72 characters or fewer, no trailing period.
- One commit per logical change.
- End every commit message with the line `Co-Authored-By: Majed Sief Alnasr <majedsiefalnasr@users.noreply.github.com>`.
- Never commit secrets, `.env` files, or customer data.

## Releases

- Every release on `main` gets a tag in the form `vX.Y.Z`.
- A release branch is closed after it merges into both `main` and `develop`.
- Each release is recorded in the CHANGELOG (added in M0).

## General rules

- Local tests: only the tests affected by the change, during normal work.
- Full test suite: before opening a PR into `main`, or at release time.
- Any change to the CI, protected branches, or repo settings is approved by the owner before we make it.
