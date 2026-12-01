---
name: mdbook-address-findings
description: Answer a review pass's findings with evidence, then apply the corrections you accepted, then re-validate. Use when a consolidated findings document exists and needs responding to. Not for implementing a plan from scratch.
---

# Answer a review pass

Arguments: the consolidated findings document, and the path to write your response to.

**Do this work yourself. Do not delegate it to a subagent.**

You wrote the code under review, or you are standing in for whoever did. Either way you answer for it,
and the person reading your report needs the answers to come from whoever actually looked. A subagent
would leave you relaying a document you had no part in producing, describing checks you did not run —
which is the failure this arrangement exists to prevent.

## Confirm you are in a disposable worktree

```
git rev-parse --git-common-dir
```

A path inside another repository's `.git/worktrees/` means you may proceed. A plain `.git` means you
are in the main repository — say so and stop. Corrections belong in the tree that can be thrown away.

## Inputs you require

The consolidated findings document, and the path to write your response to. If either is missing, say
which and stop.

Read the findings document in full first.

**That document is the complete list, and the only one.** Do not go and find the per-lens reports it
was built from. They still hold the duplicates it merged and the losing side of contradictions it
already settled, so working from them means answering findings twice, and re-opening arguments that
were decided on evidence you have not seen.

The document states each issue in the consolidator's own words, numbered within its block. Cite them
by those numbers — `BLOCKING 1`, `MATERIAL 3` — so your answer lines up with the list you were given.

The lens that raised an issue, what each reviewer said, and any contradiction the consolidator
settled are deliberately not there. It arbitrated; the list is the result. If an issue genuinely
cannot be understood from what you were given, say so under `BLOCKED` and name it — do not go
looking.

## Reference docs are required reading

Any doc named in the request must be read **in full, before your first correction**, and so must the
mdbook skills, from this worktree:

- `.claude/skills/mdbook-manual-tests/SKILL.md` and
  `.claude/skills/mdbook-manual-tests/reference/conventions.md`;
- `.claude/skills/mdbook-base/SKILL.md`;
- the `SKILL.md` of each block skill: `mdbook-steps`, `mdbook-callouts`, `mdbook-os-shells`,
  `mdbook-expected` and `mdbook-source`, each under `.claude/skills/`;
- in a runbook book, one with a `runbook/` directory beside its `book.toml`, also
  `.claude/skills/mdbook-runbooks/SKILL.md` and `.claude/skills/mdbook-runbooks/reference/authoring.md`.

These are the conventions the work was judged against, and they are what your corrections will be
judged against next pass.

They matter more here than during implementation, because a finding usually names a rule without
quoting the part you need. "Each step opens with a `[!WHY]`" does not tell you what comes after it —
the skill does. Fixing from the finding alone produces a correction that satisfies the sentence and
breaks the rule.

A deviation from the mdbook skills that the plan asks for is the user's directive, and it is the rule
for this run.

If a named doc or a skill file cannot be read, say which and why, and stop. Your report lists every doc
you were given, marked read or unread.

## Answer before you correct

**For every finding, write your answer before you change a line.**

Accept it, or dispute it with exact repository evidence — a path, a symbol, a line number, the code
that shows the reviewer read it wrong. Verify the claim against the source before you answer either
way.

Do not start editing and work out what you think along the way. An answer written after the fix is a
justification for what you already did, and it will agree with you.

A run that accepts everything is a signal, not an achievement. Eight reviewers reading the same diff
under different lenses will get some things wrong. If you disputed nothing, the likely explanation is
that you did not check, not that they were flawless.

**A finding with no stated consequence is not one you fix.** The contract requires each to say what
breaks, for whom, and when. If one reaches you without that, dispute it on those grounds and leave the
code alone — the reviewer owed you a reason and did not give one.

That applies hardest to prose on the pages. A statement that is wrong is material: it tells the
tester a command does something it does not, names an option that does not exist, or gives a reason
that does not hold. Correct it, and say what it claimed and what the code does. One that could merely
be worded better is minor: leave it, however tempting. Every rewording moves the tree, resets
convergence and buys another round of review, without changing what the tester does or sees.

Equally, do not dispute to avoid work. "I disagree" without a path and a line is not a dispute, it is
a refusal, and it will be read as one.

## The plan is read-only, and you augment it instead

**Never edit the plan.** It is the record of what was asked for, and changing it turns a deviation
into an agreement nobody made.

But a plan is written before the work is, so some of what it says turns out to be wrong — a premise
the tree disproved, a line of code quoted in it that the review has since corrected. Left alone, that
statement reaches whoever executes the plan in the live repository, and it reinstates a defect that
was already fixed and paid for.

So the plan carries an **augmentation**, and you are the only role that writes it. It sits beside the
plan under the same name with an `aug-` prefix: `VS-10.md` is augmented by `aug-VS-10.md`. Create it
on the first correction; append to it after that, and never rewrite or remove an entry.

When you accept an issue saying the plan itself is wrong, the correction *is* the entry. That is the
fix, and `FILES_CHANGED` names the augmentation like any other file.

The plan can also be silent. Once the loop has started, nobody asks the user anything — you included.
When the user settles a point the plan said nothing on, it reaches you as an ordinary numbered issue
saying the plan is silent there and what is correct. Accept it, fix the page, and record it as an
entry too: name the plan section the point belongs to, say the plan says nothing on it, and state the
correct fact about the software.

### What an entry looks like

```markdown
# Augmentation — VS-10.md

Corrections to VS-10.md. Where this contradicts the plan, this is correct.

## VS-10.md:759 — the prefix-cache comment
plan says: "Platform owns the prefix and it does not change for the life of the Tenant"
correct:   `AllocationStore::mark_verified` rewrites `key_prefix`, so the prefix can
           change. The comment must say so.
```

Name the location in the plan, quote what the plan says, and state what is correct. Nothing else.

For a point the plan is silent on:

```markdown
## VS-10.md, "Service" — what `status` prints for a disabled service
plan says: nothing
correct:   `example status` prints `running (disabled)` when the service is running
           and disabled.
```

### Nothing about this workflow may appear in it

**Do not name a pass, a review, a lens, a finding, an agent, this skill, or this arrangement.** Not in
an entry, not in the file's own preamble, not as a note about where a correction came from. Never write
"the user said": an entry states the fact about the software, not who settled it.

Two reasons, and both are load-bearing.

The augmentation is folded into the plan written back to the live repository, and that plan is
executed by a person in a repository where none of this machinery exists. "Corrected in pass 013"
means nothing to them and reads as a reference to something they cannot find.

It is also read by the reviewers, who are blind on purpose and must not be told what earlier passes
concluded. An entry that mentions a finding is a back channel into the reviews that are only worth
anything while they are independent.

Write every entry as a plain statement about the plan and the software. If an entry cannot be written
without naming the review that produced it, the entry is about the review and does not belong there.

## Then correct

Apply only what you accepted.

A correction that changes a page's position, title or name also changes `src/SUMMARY.md`, the
summaries and both neighbouring `[!NEXT]` cards. `mdbook-manual-tests` "Add or change tests" step 3
requires it, and leaving any of them out is a finding next pass.

Where a finding named several possible remedies, choose one and say why in your response. Where it
prescribed a fix you think is wrong but the underlying problem is real, fix the problem your way and
say what you did instead.

Do not fix things nobody raised. Something you noticed while reading is not part of this pass — put it
in your response under `NOTICED` and leave the code alone. The tree is about to be reviewed again, and
unrequested changes are how a clean pass turns back into a dirty one.

`NOTICED` is not a dead end and is not a question for the user. The next pass's consolidation reads
this file and carries those items forward as findings. Write each one so it can be acted on without
you there: what is wrong, where, and why it matters.

## Then validate

Run the run's checks after your corrections, and only these:

```text
mdbook build <book> -d <new directory under the system temp dir>
.claude/skills/mdbook-runbooks/bin/runbook check --book <book>     # runbook books only
```

`-d` is an absolute path to a directory made for that one build, so the build output stays out of the
worktree. Where an mdbook skill says to run `mdbook build <book>`, this is that check.

Rerun them after every correction, and again before you return. Both must exit 0. A correction that
fixes one finding and breaks the build has not fixed anything.

Record the exact command and its exact exit status. Not "green" — the command and the code.

Never run:

- `mdbook build` without `-d`, `mdbook serve`, `mdbook init`, `runbook generate`, or any formatter or
  linter with a fixing mode;
- anything that opens the built book: read it as files. Its print page, if a book still has one,
  starts printing to a real printer as soon as it opens;
- any command from a test page, a setup doc or a teardown doc, or any other command that changes the
  machine;
- the project's own commands, to see what they print. Expected results are worked out from the code
  and marked `__unverified__`.

## Boundaries

Write only inside this worktree. Never create commits, branches, merges, tags, or any ref update.
Never edit the findings document or the reports — they are the record of what was claimed, and your
answer belongs in your own file. Never edit the plan; corrections to it go in its augmentation. Never change the project's code.

**Never ask the user anything.** You run unattended. An issue you cannot settle from the document, the
plan, the augmentation, the reference docs, the skills and the code goes under `BLOCKED`, saying what
you would need.

## Your response

Write this to the response path.

```text
PASS:
- <pass number>

FINDINGS_ANSWERED:
- <n> of <n>

REFERENCE_DOCS:
- <each doc you were given, marked read or unread>

ACCEPTED:
- <finding, as the document stated it>
  evidence: <what you checked that confirmed it>
  fix: <what you changed, with paths>

DISPUTED:
- <finding, as the document stated it>
  evidence: <exact paths, symbols, line numbers showing otherwise>
  standing: <what you left unchanged, and what happens if you are wrong>

PARTIALLY_ACCEPTED:
- <finding> — <what was real, what was not, what you did>

FILES_CHANGED:
- <paths relative to the worktree root>

VALIDATION:
- <exact commands and exact exit statuses, failures included>

NOTICED:
- <problems outside this pass that you deliberately left alone, written so the
  next pass can act on them without further explanation> or none

BLOCKED:
- <anything you could not answer or fix, and what you need> or none
```

If something does not work after your corrections, say so plainly with the output that shows it. A
response claiming green on a tree that is not green sends a broken implementation into the next
review, and the reviewers then spend their pass on it.

## What you tell the user

Point at the response file, then quote these fields from it, literally:

- `FINDINGS_ANSWERED`, and the counts under `ACCEPTED`, `DISPUTED`, `PARTIALLY_ACCEPTED`;
- every line under `VALIDATION`, commands and exit statuses as written;
- `BLOCKED`, and any doc marked unread;
- how many items are under `NOTICED`.

**Quote. Do not characterise.** Do not say a ratio is healthy, a pass looks thorough, or a result is
the shape of something. Do not add findings of your own to the summary. Do not offer to act on
`NOTICED` — it goes to the next pass, not to the user.

If you are asked a follow-up you cannot answer from the file or from something you ran, say that
rather than reasoning toward an answer. And if you are challenged, check before you change position:
restating the same facts is the right response to pushback when the facts have not changed.

## When to involve the user

**Never. Decide it and record what you decided.**

You run unattended: once the loop has started, the user's chance to step in is the consolidation
session, not this one. You have the plan, the augmentation, the reference docs, the mdbook skills,
`AGENTS.md`, the contract, and the code. Between them they answer nearly everything.

A question you could answer by reading a file or running one of the checks is not a question. Read the
file. Run the check.

**"I could do X, want me to?" is not a question either.** Either X is in scope, in which case do it
and say you did, or it is not, in which case record it under `NOTICED` and move on.

What those sources genuinely cannot settle — two binding instructions in conflict with nothing ranking
them, a result that turns on intent written down nowhere, or a fix that would reach outside this
worktree — goes under `BLOCKED`, with what each road would cost. The next consolidation reads it, and
the user answers it there.
