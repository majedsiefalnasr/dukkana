# Matt Workflow

Development follows the skills of Matt Pocock. Each step below says when to use the skill, what it produces, and what to avoid.

## Order

1. **`/setup-matt-pocock-skills`** (once; the owner runs it personally): sets the tracker (GitHub Issues), the labels, and where the docs live. The output is in `AGENTS.md` and `docs/agents/`.
2. **`/grill-with-docs`** before each milestone: the goal is discussed in detail. Output: terms in `GLOSSARY.md` and decisions in `docs/adr/`. The discussion is also recorded in GitHub Issues, as described in `AGENTS.md` under "Milestone and ticket workflow".
3. **`/to-spec`**, then **`/to-tickets`**: publish the canonical spec in the milestone tracking issue, then split it into vertical GitHub issues with blocking links. Use `/research` when facts need verification, not as a mandatory extra stage.
4. **`/implement`** or **`/implement-spec`** with **`/tdd`** for each ticket: red, then green, then refactor.
5. **`/code-review`** on each diff, and **`/pr`** for each Pull Request.
6. **`/retro`** after each milestone, to improve the working environment: rules, checks, and docs, not only code.

## Documentation ownership

- GitHub Issues are canonical for milestone scope, specs, acceptance criteria, tickets, exceptions and closeout. Record temporary discussion drafts there once approved; remove local duplicates only after verifying their unique content is preserved and references are updated.
- Keep durable knowledge in the repository: roadmap (`docs/PLAN.md`), glossary, ADRs, agent instructions, primary-source research, security/licensing reviews and reproducible measurement evidence. Link to the canonical issue instead of repeating its spec or status.
- Name documentation by its subject, not a milestone identifier (for example, `desktop-performance-baseline.md`). Milestones may be mentioned in titles, contents and issue references; ADR sequence numbers remain valid.

## Ticket rules

- Each ticket is a small **vertical slice**, from start to end, for example "receive a device from the screen down to the database", not "build the whole database first".
- Each ticket declares its blockers explicitly.
- A ticket that is ready for implementation gets the label `ready-for-agent`. A ticket that needs an owner decision gets `ready-for-human`.
- Tickets created by `/to-tickets` are already ready for implementation, so they are not triaged again. Triage is only for problems and requests that come from outside.

## Implementation and review gates

- Acceptance evidence: map each acceptance criterion to an observable test or an explicit unverified/deferred item. For performance, label the measured seam (engine, application service, or built app); evidence for one seam does not prove another. The reviewer checks the mapping as well as the result.
- Destructive or replacing operations: review ownership boundaries and test the intended target, unrelated data that must survive, interruption, and retry wherever applicable.
- Platform-specific changes: review the affected paths on each supported OS, especially file handles, locking, key stores, and conditional compilation. Use existing native CI as the verification gate. Consider build-cache changes only when measured CI time justifies them.
- Delegation: give each implementer a bounded slice, the settled decisions, expected behavior, affected tests, and a completion criterion. Split independently verifiable fixes; report incomplete work explicitly.
- Effort: record available time by ticket and role for implementation, tests/review, CI waiting, and rework. Keep waiting separate from engineering effort; mark missing measurements rather than inventing them.

## Milestone closeout

- [ ] Verify the integration PR's final head and required checks, then verify the merge into `develop`.
- [ ] Close accepted tickets, link the integration PR and any owner-approved exceptions; leave deferred follow-ups open.
- [ ] Record closeout in the tracking issue, link the actual merge and retained evidence, and update the project plan with a concise status and open gates. Distinguish engineering acceptance from release clearance.
- [ ] Run `/retro` and record approved workflow improvements.
- [ ] Remove merged ticket worktrees and local branches using the cleanup rules in `AGENTS.md`; retain unmerged prototype work until its disposition is agreed.

## General rules

- `/wayfinder` is for a large, vague project that does not fit in one session. It is not for the defined milestones in `docs/PLAN.md`.
- `/prototype` is for a hard design question that is settled by trying it, for example comparing UI libraries. A prototype is kept on a `prototype/<name>` branch cut from `develop`, in a separate folder, and never enters the production code.
- `/research` is for reading primary sources and verifying facts (libraries, laws, platform settings). Output: a Markdown file that cites its sources.
- Git flow, commit rules, and PR rules are in `docs/agents/git-flow.md`.
- Any external action (push, opening a PR, creating labels or repos) happens only after the owner approves it.
