# Claude Code collaboration guide

Read `AGENTS.md` before doing any PPA work. Then read the matching role file under `Agents/` and the assigned issue, including its latest comments. This guide adds PPA-specific context; it does not override the shared ethos.

## Check current work first

- Verify the live GitHub project #4, the issue status, issue comments, open PRs, and branch before editing. Treat old chat summaries and local notes as potentially stale.
- Work only on an explicitly assigned task. Check for an existing branch or PR and coordinate with its owner before touching overlapping files.
- Check out every file before editing it, and check it in when the change is merged or dropped. Follow `Context/File-Checkout.md`.
- Keep work on a task-specific branch. Do not force-push, merge, or change the project board. The PM or human handles board changes, and only the PM or human may merge after required approvals.
- Use the issue thread for project updates. Ask the PM when scope, ownership, or approval requirements are unclear.

## Project context

PPA is an offline Rust desktop purchase-priority application. The library in `src/` holds the calculation, ranking, budget, persistence, and session, and has no dependencies. The desktop app in `desktop/` is built with Slint and has two styles, Reactor and Art Deco, with shared dialogs and behavior. Preserve offline operation and stored-data compatibility unless the assigned task explicitly changes them.

Read the current README and relevant files before relying on this summary. For UI work, inspect `desktop/src/` and `desktop/ui/`; for domain, ranking, budget, or persistence work, inspect the matching module and existing callers.

## Testing and human review

- Follow `AGENTS.md` for test approval. Do not add tests without human approval; use existing approved checks as directed by the task.
- Developers verify their own changes and report exact commands and results. Do not claim GUI behavior is verified from a compile check alone.
- Every human action needs an unchecked Markdown checkbox in the issue. Only the human checks it.
- Human testing and visual review issues need working links to the exact downloadable build and, for visual review, downloadable screenshots before entering Testing. Keep artifact links current and say when temporary Actions artifacts expire.
- Never move an issue to Complete or merge gated work until the required human boxes and reviews are complete.

## Handoff

Before stopping, report the branch/PR, files changed, files still checked out, checks run, artifact links, remaining blockers, and the next owner. Do not leave a second worker guessing whether a change is in progress or ready for review.
