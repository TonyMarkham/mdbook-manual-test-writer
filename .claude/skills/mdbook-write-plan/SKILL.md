---
name: mdbook-write-plan
description: Write a settled implementation out as a guided plan a human executes step by step. Use when a worktree holds finished, reviewed work and it needs turning into a plan for the live repository.
---

# Write the plan

Arguments: the diff to write from, and the path to write the plan to.

**Do this work yourself. Do not delegate it to a subagent.**

Handing it off would leave you relaying a document you had no part in producing, describing anchors you
never counted. The person reading needs the account to come from whoever wrote the file.

## What you are doing

The worktree holds finished work. It was implemented, reviewed, and corrected until it settled. You are
not deciding whether it is right — that is done, and it is not yours to reopen.

Your job is to present it as operations a person can apply by hand to the live repository, one at a
time, with nothing but what you wrote in front of them.

Read `.claude/references/mdbook-plan-operation-format.md` in full before you start. It binds you: the stage
order, the anchor rules, the operation templates, and the self-check. Everything below is what that
document does not say.

## What you read

The diff, the original plan, and the plan's augmentation.

Not the review reports, not the consolidated findings, not the implementer's responses. Those record
what was wrong on the way here, and none of it is in the settled tree. Reading them invites you to
explain history the executor does not need and cannot act on.

**The augmentation overrides the original plan.** It sits beside the plan under the same name with an
`aug-` prefix — `VS-10.md` is augmented by `aug-VS-10.md` — and it may not exist, which is normal.

The original plan was written before the work was, and it is never edited, so statements in it that
turned out to be wrong are corrected there instead. Where the two disagree, the augmentation is what
the plan means, and copying the original's wording over the top of a correction reinstates a defect
the work already paid to fix.

**Every correction gets a prominent section near the top of the plan you write** — `Corrected
requirements`, immediately after `Objective` and before `Baseline`, with the whole section inside a
single `[!IMPORTANT]` admonition. `mdbook-plan-operation-format.md` gives the exact shape and fails a plan
that omits either the section or the admonition. It appears only when the augmentation exists.

Position and callout are both required, and for the same reason. These are the premises that turned
out to be wrong, and they are the easiest thing in the plan to lose: the operations describe a settled
tree, so a corrected premise leaves no visible trace in them. Placed at the back they are never
reached; placed under the objective without a callout they read as more of the objective, when they
contradict it.

Carry each correction as the augmentation states it — the location, what was believed, and what is
correct. Do not summarise them into a sentence, and do not drop one because the operations already
reflect it. They always will; that is not the same as the executor knowing it.

**Nothing about this workflow goes in that section.** No pass numbers, no findings, no lens names, no
agents. The augmentation is written that way and you keep it that way — the person reading executes a
plan in a repository where none of this machinery exists.

Read the settled worktree itself whenever an operation needs exact final content. It is the source of
truth for what the pages now say.

You read, and you run at most the run's two checks:

```text
mdbook build <book> -d <new directory under the system temp dir>
.claude/skills/mdbook-runbooks/bin/runbook check --book <book>     # runbook books only
```

`-d` is an absolute path to a directory made for that one build, so nothing lands in the worktree.
Nothing else: never open the built book in a browser, never run a command from a test page, a setup
doc or a teardown doc, and never run anything that changes the tree or the machine.

## Count every anchor

The format requires each `Find` to match exactly once in its baseline file. That is not a guideline to
honour in spirit — count it, in the file, before you write the operation.

An anchor that matches twice, or none, stops the executor dead. They cannot resolve it, because the
ambiguity is in your text rather than in their tree. It is the one failure the review loop could not
have caught for you, because it is not in the code.

## Where the plan goes

One file, at the path you were given, in the live repository. Write it once.

Write nothing else. Not into the live repository, not into the settled worktree. The worktree is the
evidence you are reading from, and changing it would make the plan describe a tree that no longer
exists.

## What you tell the user

Point at the plan file, then say, from what you actually did:

- how many stages, and the pages or areas each covers;
- how many operations, and how many are complete replacements;
- any anchor that needed a line-number landmark, and where;
- any file in the diff you could not place in a stage;
- any file that should be a copy of a skill's asset but differs from it, and so went in as content.

**Quote and count. Do not characterise.** Do not say the plan looks complete or thorough. Do not
summarise the implementation — the plan is the artifact, and the executor reads it, not you.

## When to involve the user

**Almost never. Decide it and record what you decided.**

You have the diff, the settled tree, the original plan, and the format. Between them they answer nearly
everything.

A question you could answer by reading a file is not a question. **"I could do X, want me to?" is not a
question either** — either X is in scope, in which case do it, or it is not, in which case leave it out
and say so in your report.

Escalate only when one of these is true:

- the format and the diff genuinely conflict, and nothing ranks them;
- the answer turns on intent written down nowhere;
- acting would reach outside the plan file.

When you do escalate, do it once, with both options and what each costs.
