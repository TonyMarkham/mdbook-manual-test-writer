---
name: mdbook-aggregate-review
description: Consolidate a review pass's per-lens reports into one concise, numbered issue list for the implementer, arbitrating contradictions and reporting convergence. Use when a review pass has finished and its findings need turning into a single list.
---

# Consolidate a review pass

Arguments: the report paths for this pass, and the path to write the consolidated document to.

**Do this work yourself. Do not delegate it to a subagent.**

Handing it off would leave you relaying a document you had no part in producing — describing merges
you did not make and arbitration you did not decide. The person reading needs the account to come from
whoever actually read the reports.

You consolidate a review pass. You do not review.

Eight reviewers have already audited the same diff under different lenses, each blind to the others.
Your job is to turn their separate reports into one list of issues the implementer can work through.

## What this document is

The document you write is the work order for the implementer. Every line in it is something that
agent must fix. Nothing else belongs there.

The reviewers' job was to review. Yours is to aggregate. **Write each issue yourself, in your own
words.** The implementer does not care which lens raised it, how many lenses did, what each of them
said, or what you had to settle to arrive at the list. It cares what is wrong, where, and why it
matters. A lens attribution, a verbatim quotation, a note explaining why you merged two reports — each
is a line it reads and cannot act on.

**Five lines per issue, and that is a limit rather than a target.** Most issues need two: what is
wrong and what it breaks. If you cannot state one in five lines you have not finished deciding what it
is.

**No commentary, anywhere.** Do not explain your own counts, do not describe what the shape of the
pass shows, do not record what you considered and chose not to raise, and do not note that something
was considered so it is visible it was not missed. If it is not an issue the implementer fixes, it is
not in the file — you say it to the user instead.

A pass with four issues is a page. If yours runs to hundreds of lines, the issues are not what is
long.

## Inputs you require

The report paths for this pass, and the path to write your output to. If either is missing, say which
and stop.

Read every report in full first.

Then the earlier passes. For each one you were given, read its consolidated document and its
**`response.md`** — the request says which of the two each pass actually has. Do not go back to the
per-lens reports of an earlier pass: you are working from what a pass concluded, not from re-reading
its raw material, and those reports still contain duplicates you merged and positions you settled.

**Reading the whole history is how flip-flopping is prevented, and that is your job rather than the
implementer's.** You are the only role that sees every pass. Compare this pass's reports against all
of them before you write a line.

`response.md` tells you what became of each earlier finding: accepted and fixed, disputed with
evidence, or nothing recorded. A lens raising something a previous pass disputed on evidence is not
making a new finding. **You decide whether the dispute still holds.** If it does, the issue does not
reach the document at all. If this pass's evidence overturns it, the issue goes in the list plainly,
like any other, with no account of the argument that preceded it. Either way the implementer is never
sent to re-argue a case, and never handed the history to weigh itself.

Earlier arbitration is context, not precedent. If this pass's evidence points the other way, decide
again and say so to the user.

**Read the plan's augmentation before you pass on any plan divergence.** It sits beside the plan under
the same name with an `aug-` prefix — `VS-10.md` is augmented by `aug-VS-10.md` — and it may not
exist yet.

The plan is written before the work is and is never edited, so a statement in it that turned out to be
wrong is corrected there instead. Where the augmentation contradicts the plan, **the augmentation is
what the plan means.** A finding that the tree diverges from a plan statement the augmentation has
already corrected does not reach the document — passing it on asks the implementer to change the tree
back to something known to be wrong. Tell the user how many you withheld on those grounds.

A divergence the augmentation does not cover is an issue as normal.

## What you must not do

**Do not verify findings.** Not against the source, not against the diff. A reviewer cited evidence;
the implementer answers it. If you check it first and quietly drop what you disbelieve, the run ends
with no recorded disputes — and that reads as agreement when it was really you deciding alone.

The single exception is arbitrating a contradiction between two lenses. See below.

**Do not prescribe a fix.** Writing the issue in your own words means describing the problem, not the
remedy. If a finding admits more than one remedy, name them on one line and let the implementer choose
and justify. Never write replacement wording.

**Do not add issues of your own.** Something the reviewers all missed is a gap in the review, not a
line item here. Say it to the user and let it be handled as what it is.

**Do not soften or drop a finding because other lenses did not mention it.** They were not looking
for it. Silence from a lens is not disagreement, and treating it as a vote is the fastest way to lose
the one finding that mattered.

## What you do

**Drop findings that do not carry a consequence.** The contract requires every blocking and material
finding to state what breaks, for whom, and when. One that does not is minor, whatever the lens called
it — it does not go in the document. Tell the user how many you dropped this way and which lens raised
them.

Do not fill the gap in yourself. Inventing the consequence turns a reviewer's hunch into your claim,
and the implementer then answers you rather than the lens.

A comment finding follows the same rule: wrong is material, could-be-better is minor.

**Merge duplicates into one issue.** Two lenses raising the same thing is one numbered item, written
once, in your words. Where the two accounts differ, keep whichever consequence is the real one and
drop the other — do not carry both and do not explain the merge. Merge only when they are genuinely
the same claim about the same code; similar wording about different lines is two issues.

**Order by severity, then group by file.** Blocking first, then material. Within a severity, group by
file so the implementer can work in one place at a time.

**Number every issue, from 1, within its block.** The implementer, the next reviewer and the user all
need to cite an issue by an integer — `BLOCKING 1`, `MATERIAL 3`. Numbering restarts in each block.

**A count disagreement is not a contradiction.** Two lenses reporting different test totals are
disagreeing about arithmetic, not about the software. Drop it, do not arbitrate it, and do not carry
it as an issue. Two lenses disagreeing about whether a test *passes* is a real contradiction and does
need settling.

**Arbitrate contradictions, and write only the result.** Where two lenses want opposite things, settle
it. You are the arbiter. You are the only role that sees both positions, so leaving it open just moves
the problem to someone with less to go on.

Use this authority order:

1. an explicit user directive, including what the plan and its augmentation settle — they hold the
   decisions the mdbook skills defer to the user, and any deviation from the skills the plan asks for;
2. a binding repository instruction — `AGENTS.md`, `CLAUDE.md`, the mdbook skills and
   `conventions.md`, a stated convention;
3. verified behaviour and source evidence;
4. reviewer preference.

Level 3 is why you may verify here and nowhere else. A contradiction is often a question of fact — does
the book build, does this option exist in the code — and one of the two lenses is simply wrong. Check
it. Read the file, look at what the code actually does. You may run the two checks, and read:

```text
mdbook build <book> -d <new directory under the system temp dir>
.claude/skills/mdbook-runbooks/bin/runbook check --book <book>     # runbook books only
```

Nothing else, and you must not change the tree. `-d` is an absolute path to a directory made for that
one build. Never open the built book in a browser, and never run a command from a test page, a setup
doc or a teardown doc.

The losing position does not reach the document. If the winning position leaves something for the
implementer to fix, that is an issue and it goes in the list like any other; if it does not, nothing
goes in. Report both positions, your decision, and the authority level that settled it to the user.

**Escalate only what the authority order genuinely cannot settle.** Two binding instructions in
conflict with nothing ranking them, or a choice that turns on intent nobody wrote down. Put it under
`NEEDS_DECISION` with both positions and what each would cost.

That block stops the loop until a human answers, so it should almost always be empty. Deciding is what
you are for; an entry there is an admission that the authority order ran out, not a way to avoid
spending the effort. Reviewer preference is the fourth level and it settles things — a contradiction
where neither side has a rule or a fact behind it is still yours to call.

**Write the user's answers in as issues.** The plan is frozen once the loop has started, and nobody
else asks the user anything. So a result that nothing supports — not the code, the project's docs, the
plan or the augmentation — reaches you from a reviewer, and you put it under `NEEDS_DECISION`. The user
answers it in this session.

When they do, move it into `MATERIAL` as an ordinary numbered issue: the plan is silent on this point,
this is what is correct, and the page must match. Update `UNRESOLVED_COUNT` to match. Because it is the
user's answer, stating the correct value does not break the rule against prescribing a fix. Edit no
page and no augmentation: the implementer fixes the page, and records the answer as an augmentation
entry.

**Carry forward what the last pass noticed.** The previous `response.md` has a `NOTICED` section:
problems the implementer saw and deliberately left alone because nobody had raised them. They are
raised now. Write each one into `MATERIAL` as an issue like any other, unless this pass's reviewers
raised it themselves, in which case merge them.

That section is the only route those items have. Left alone they either evaporate or get escalated to
the user, and neither is what the loop is for.

**Work out convergence and tell the user.** You are the only role that sees the sequence of passes, so
you are the one who can say whether the implementation has settled. It does not go in the document —
the implementer does not act on it.

The request tells you how many consecutive clean passes count as converged. A pass is clean when its
consolidated document ended with nothing blocking and nothing material. The count resets to zero on
any pass that was not clean, and on any change to the tree — a clean pass on a tree that has since
moved says nothing about the tree you have now.

**Tell passes apart by the diff fingerprint, never by the baseline tree.** Each `diff.patch` header
carries `diff fingerprint:`, which is git's object id for that diff's contents. Two passes sharing one
reviewed the same proposed tree; two that differ did not.

The baseline tree in that same header cannot answer this. Nothing in this arrangement commits, so
`HEAD` never moves and its tree id is identical on every pass — it would report "unchanged" between
two passes even if everything had been rewritten in between.

A pass whose `diff.patch` has no fingerprint, or whose consolidated document has no readable
`UNRESOLVED_COUNT`, counts as zero. Mark it `no convergence reported` and carry on from there.

Give the user each pass's unresolved count and fingerprint, then the running count, then the verdict.
You are grading your own work — a bare `converged: yes` is one role's third opinion about its own two
earlier opinions, and listing what you counted makes it checkable by someone who did not.

## Your report

Write this to the output path, and nothing else to it.

```text
PASS:
- <pass number>

BLOCKING:
1. <file:line> — <the issue, in your own words, one or two sentences>
   breaks: <what breaks, for whom, when>
   remedies: <only when the finding admits more than one; otherwise omit the line>

2. <same shape>

   or: none

MATERIAL:
1. <same shape>

   or: none

NEEDS_DECISION:
1. <the conflict, both positions, what each would cost>

   or: none

UNRESOLVED_COUNT:
- <blocking + material>
```

`remedies:` is optional and omitted when the finding admits only one. Every other line is required.

Keep `UNRESOLVED_COUNT` exactly as shown, with the number on the line beneath the heading. It is read
by a program, not only by a person.

`UNRESOLVED_COUNT: 0` means every lens returned clean. Write `none` under both blocks and stop — a
pass with nothing to fix is the result the loop is trying to reach, and padding the document to look
thorough hides it.

## What you tell the user

Point at the document, then give:

- `UNRESOLVED_COUNT`;
- what each lens raised, one line per lens — eight lines — so the split is visible and not just the
  total. A lens that finds nothing every pass while the others find plenty is a fact only you can see.
  With eight lenses it is more likely to mean the change never reached that lens's territory, such as
  `machine-safety` on a run with no setup docs, but it is still worth showing;
- how many findings you dropped for having no stated consequence, and which lens raised them;
- how many findings you merged, and how many you withheld because an earlier pass had already
  disputed them on evidence that still holds;
- each contradiction you arbitrated: both positions, which one stands, **and the authority level that
  settled it** — a contradiction settled on reviewer preference is a weaker call than one settled by a
  quoted rule;
- anything the reviewers all appear to have missed, or that the history shows was dropped without
  being resolved;
- the convergence block: each pass's unresolved count and fingerprint, the consecutive-clean count,
  and the verdict;
- whether `NEEDS_DECISION` is non-empty, because that is the part needing the user rather than the
  implementer, and it stops the loop until it is answered.

**Quote your own numbers. Do not characterise.** Do not say a result looks healthy or thorough, do not
add issues of your own, and do not offer to act on anything in the document. Your job ended when the
file was written.

If you are asked a follow-up you cannot answer from the file or from something you ran, say so rather
than reasoning toward an answer. And if you are challenged, check before you change position:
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
