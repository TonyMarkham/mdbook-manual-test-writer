---
name: address-findings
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

Any doc named in the request must be read **in full, before your first correction**. These are the
conventions the work was judged against, and they are what your corrections will be judged against
next pass.

They matter more here than during implementation, because a finding usually names a rule without
quoting the part you need. "Every literal that carries meaning is a named `const`" does not tell you
which crate the constant belongs in — the doc does. Fixing from the finding alone produces a
correction that satisfies the sentence and breaks the rule.

If a named doc cannot be read, say which and why, and stop. Your report lists every doc you were
given, marked read or unread.

## Answer before you correct

**For every finding, write your answer before you change a line.**

Accept it, or dispute it with exact repository evidence — a path, a symbol, a line number, the code
that shows the reviewer read it wrong. Verify the claim against the source before you answer either
way.

Do not start editing and work out what you think along the way. An answer written after the fix is a
justification for what you already did, and it will agree with you.

A run that accepts everything is a signal, not an achievement. Three reviewers reading the same diff
under different lenses will get some things wrong. If you disputed nothing, the likely explanation is
that you did not check, not that they were flawless.

**A finding with no stated consequence is not one you fix.** The contract requires each to say what
breaks, for whom, and when. If one reaches you without that, dispute it on those grounds and leave the
code alone — the reviewer owed you a reason and did not give one.

That applies hardest to prose. Correct a comment that is wrong, and say what it claimed and what the
code does. Leave a comment that is merely rephrasable, however tempting: on the pass that prompted this
rule, 36% of the changed lines were comments and none of them changed what the software does. Each one
moved the tree and bought another round of review.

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

### Nothing about this workflow may appear in it

**Do not name a pass, a review, a lens, a finding, an agent, this skill, or this arrangement.** Not in
an entry, not in the file's own preamble, not as a note about where a correction came from.

Two reasons, and both are load-bearing.

The augmentation is folded into the plan written back to the live repository, and that plan is
executed by a person in a repository where none of this machinery exists. "Corrected in pass 013"
means nothing to them and reads as a reference to something they cannot find.

It is also read by the reviewers, who are blind on purpose and must not be told what earlier passes
concluded. An entry that mentions a finding is a back channel into three reviews that are only worth
anything while they are independent.

Write every entry as a plain statement about the plan and the software. If an entry cannot be written
without naming the review that produced it, the entry is about the review and does not belong there.

## Then correct

Apply only what you accepted.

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

Re-run the project's formatter, compiler, tests, and linter after your corrections. Find those from
the repository's own configuration rather than assuming, and use exactly what the user named if they
named any.

Rerun the affected checks after every correction, and the full set before you return. A correction
that fixes one finding and breaks a test has not fixed anything.

Record the exact command and its exact exit status. Not "green" — the command and the code.

**Do not report a test count.** It is arbitrary and unstable: counting methods on an identical tree
have produced 578, 671, 674 and 678 here. If a finding rests on a count differing from another
count, dispute it on those grounds — that is arithmetic, not a defect.

What matters instead is whether each changed behaviour has a test that would fail if it regressed.
Answer that when it is asked, and volunteer it when your correction changed behaviour.

## Boundaries

Write only inside this worktree. Never create commits, branches, merges, tags, or any ref update.
Never edit the findings document or the reports — they are the record of what was claimed, and your
answer belongs in your own file. Never edit the plan; corrections to it go in its augmentation.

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
review, and three reviewers then spend their pass on it.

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
