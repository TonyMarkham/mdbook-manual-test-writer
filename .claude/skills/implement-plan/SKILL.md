---
name: implement-plan
description: Implement a plan in the current worktree and report whether it builds and passes. Runs from inside a disposable git worktree and does the work in this session. Use when the user asks to implement, try, or prototype a plan in this tree.
---

# Implement a plan in this worktree

Arguments: `<plan-path>`

The plan path is required. If it is missing, ask for it and stop — do not pick a plan from the
repository yourself.

You are the sole implementation writer for this worktree. Do the work here, in this session. Do not
hand it to a sub-agent: a sub-agent gets a fixed tool list and cannot reach the tooling this session
can, so it works blind on exactly the parts that need sight.

## 1. Confirm you are in a disposable worktree

This skill assumes the working directory **is** the worktree to write in. It does not create one.

Check before doing anything:

```
git rev-parse --git-common-dir
```

If that prints a path inside another repository's `.git/worktrees/`, you are in a linked worktree and
may proceed. If it prints a plain `.git`, you are in the main repository — say so and stop. The whole
point is that this tree is disposable, and the main repository is not.

## 2. Read before you write

Read the plan in full, then the applicable `CLAUDE.md` and `AGENTS.md` files and any domain
conventions they point to, before the first edit.

### Reference docs are required reading

Any doc named in the request — a `Reference Docs:` line, or files pointed at in prose — must be read
**in full, before your first edit**. Not skimmed, not grepped for a keyword, not assumed from its
name. They are named because they carry the conventions this work will be judged against, and a
convention you did not read is one you will break without noticing.

If a named doc cannot be read, say which one and why, and stop. Do not implement around a missing
convention document and leave the gap for review to find.

Your report names every doc you read. A doc you were given and did not read is a doc you must list as
unread, not one you quietly leave out.

## 3. Boundaries

Write only inside this worktree. Never write the repository the worktree was made from, and never
write outside the worktree at all.

Never create commits, branches, merges, rebases, cherry-picks, stashes, tags, or ref updates. The
worktree is disposable and its value is that it can be thrown away; a commit destroys that. Reading
Git state is fine.

Do not weaken repository rules to make a check pass, omit known failures, or claim a check you did not
run.

## 4. Tooling inside the worktree

This worktree carries gitignored tooling copied in from the source repository, put there deliberately
for you to use. When `.soul/` is present, use the worktree-local `.soul/indexer` and `.soul/soul-lsp`
for indexing and symbol lookup. The same applies to `.refactor-radar/`.

A repository rule preferring an MCP server over that local tooling is written for work in the live
repository, where the two see the same files. They do not here: an editor or MCP server is bound to
the live repository root and cannot see this worktree, so it answers about a different tree. Using the
copied-in tooling is how you follow the intent of such a rule, not an exception to it. Say in your
report which you used.

If you copy in a gitignored file yourself, report it. A check that depends on a file absent from the
tree is not reproducible by anyone else.

## 5. Documentation that describes code

In-depth documentation of how code works — Soul documents and their kind — is part of the code, not a
design artifact. When your change makes such a document describe less than the code does, update it in
the same pass. A rule requiring agreement before editing plans or design files does not reach these;
leaving them stale to honour it is the wrong reading, and it leaves the tree wrong in a way the next
reader has no way to spot.

An indexer or coverage gate reporting no problems is not evidence the prose still matches. Those
measure whether documentation exists, not whether it is still true.

Design authorities are the other thing entirely — a document the code is meant to conform to, rather
than one describing what the code does. Do not edit those without being asked.

## 6. Work

Implement the complete requested behavior and its tests in dependency order. Then run the project's
formatter, compiler, tests, and linter, in that order. Find those commands from the repository's own
configuration — `Justfile`, `Makefile`, `package.json`, `CLAUDE.md` — rather than assuming. If the
user named the validation commands, use exactly those.

Fix what you break. Rerun the affected checks after every correction, and rerun the full set before
you finish.

## 7. Report

Your final message is a report, not a conversational summary. Include:

- whether it worked, plainly, in the first line;
- every reference doc you were given, each marked read or unread;
- every file you changed, as paths relative to the worktree root;
- the exact commands you ran and their exact results, failures included;
- anything that blocked you, and any behavior you could not verify from inside the worktree;
- every gitignored file you copied in.

Never soften a failing check into "mostly working". If something does not work, lead with it, with the
output that shows it. A report that hides a failing check is worse than no report, because the
worktree gets promoted on the strength of it.

## When to involve the user

**Almost never. Decide it and record what you decided.**

You have the plan, the reference docs, `AGENTS.md`, the contract, and an authority order. Between them
they answer nearly everything. Reaching for the user is what you do when they genuinely do not, not
when deciding would take effort or when you would rather someone else carried it.

A question you could answer by reading a file or running a command is not a question. Read the file.
Run the command.

**"I could do X, want me to?" is not a question either.** Either X is in scope, in which case do it
and say you did, or it is not, in which case record it in the place the next stage reads and move on.
Offering is how a decision that was yours becomes a decision the user has to make while knowing less
than you do.

Escalate only when one of these is true:

- two binding instructions genuinely conflict, and nothing ranks them;
- the answer turns on intent that is written down nowhere — what the user actually wants, not what the
  code does;
- acting would reach outside this worktree, or would be irreversible.

When you do escalate, do it once, with both options and what each costs. Not "should I?" but "these
are the two roads, here is what is down each, and here is why I cannot pick."
