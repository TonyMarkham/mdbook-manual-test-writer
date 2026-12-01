---
name: review-verification-operations-security-and-order
description: Run one fresh audit of an implementation diff through the verification-operations-security-and-order lens, writing the report to a given path. Use when asked to review a worktree under this specific lens.
---

# Review under the `verification-operations-security-and-order` lens

Arguments: `<diff-path> <report-path>`, plus whatever plan and reference docs came with the request.

## Hand it straight to the agent

Launch the `audit-verification-operations-security-and-order` agent. Give it, verbatim:

- the lens name, `verification-operations-security-and-order`;
- the diff file path;
- the report file path;
- the worktree path and baseline tree, if the request named them;
- the plan and every reference doc named, exactly as given.

If the diff path or the report path is missing, say which and stop. A reviewer that invents either one
audits the wrong thing or writes where nobody will look.

## Do not review it yourself

This is the whole point of the skill, not a formality.

The agent may write exactly one file, its report, and has no `Edit` tool at all. This session has
both. An audit done here can quietly change the tree it is auditing — a formatter run to "check"
something rewrites source, and the other two lenses are then reading a different tree than the one
they were given. The restraint lives in the agent, so the audit has to happen in the agent.

The agent may and should run the compiler, the linter and the tests. What it may not do is edit
anything, and that is enforced by the tools it holds rather than by it remembering.

Do not summarise the diff for the agent, and do not pre-judge which parts matter. Every lens reads the
same complete diff; deciding on its behalf is how one pass ends up reviewing a different change than
the other two.

## Afterwards

The agent writes its report to the given path and answers with a one-line pointer to it. Relay that
pointer and nothing else. Do not restate the findings, soften them, or add your own reading — the
report is the artifact, and something downstream reads the file.
