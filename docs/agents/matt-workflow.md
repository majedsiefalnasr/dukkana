# Matt Workflow

Development follows the skills of Matt Pocock. Each step below says when to use the skill, what it produces, and what to avoid.

## Order

1. **`/setup-matt-pocock-skills`** (once; the owner runs it personally): sets the tracker (GitHub Issues), the labels, and where the docs live. The output is in `AGENTS.md` and `docs/agents/`.
2. **`/grill-with-docs`** before each milestone: the goal is discussed in detail. Output: terms in `GLOSSARY.md` and decisions in `docs/adr/`. The discussion is also recorded in GitHub Issues, as described in `AGENTS.md` under "Milestone and ticket workflow".
3. **`/to-spec`**, then **`/to-tickets`**: each milestone becomes a spec, and the spec is split into vertical tickets with blocking links.
4. **`/implement`** or **`/implement-spec`** with **`/tdd`** for each ticket: red, then green, then refactor.
5. **`/code-review`** on each diff, and **`/pr`** for each Pull Request.
6. **`/retro`** after each milestone, to improve the working environment: rules, checks, and docs, not only code.

## Ticket rules

- Each ticket is a small **vertical slice**, from start to end, for example "receive a device from the screen down to the database", not "build the whole database first".
- Each ticket declares its blockers explicitly.
- A ticket that is ready for implementation gets the label `ready-for-agent`. A ticket that needs an owner decision gets `ready-for-human`.
- Tickets created by `/to-tickets` are already ready for implementation, so they are not triaged again. Triage is only for problems and requests that come from outside.

## General rules

- `/wayfinder` is for a large, vague project that does not fit in one session. It is not for the defined milestones in `docs/PLAN.md`.
- `/prototype` is for a hard design question that is settled by trying it, for example comparing UI libraries. A prototype is kept on a `prototype/<name>` branch cut from `develop`, in a separate folder, and never enters the production code.
- `/research` is for reading primary sources and verifying facts (libraries, laws, platform settings). Output: a Markdown file that cites its sources.
- Git flow, commit rules, and PR rules are in `docs/agents/git-flow.md`.
- Any external action (push, opening a PR, creating labels or repos) happens only after the owner approves it.
