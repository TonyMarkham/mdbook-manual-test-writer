---
name: mdbook-implement-plan
description: Write manual testing docs into an mdBook from a plan, in the current worktree, following the mdbook skills, and report whether the book builds. Runs from inside a disposable git worktree and does the work in this session. Use when the user asks to write the manual testing docs a plan describes in this tree.
---

# Write manual testing docs from a plan in this worktree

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

Read these in full, in this order, before the first edit:

1. The plan, then its augmentation if there is one. It sits beside the plan under the same name with
   an `aug-` prefix — `VS-10.md` is augmented by `aug-VS-10.md` — and where it contradicts the plan,
   it is what the plan means.
2. The applicable `CLAUDE.md` and `AGENTS.md` files, and every reference doc named in the request.
3. The mdbook skills, from this worktree:
   - `.claude/skills/mdbook-manual-tests/SKILL.md` and
     `.claude/skills/mdbook-manual-tests/reference/conventions.md`;
   - `.claude/skills/mdbook-base/SKILL.md`;
   - the `SKILL.md` of each block skill: `mdbook-steps`, `mdbook-callouts`, `mdbook-os-shells`,
     `mdbook-expected` and `mdbook-source`, each under `.claude/skills/`;
   - in a runbook book, one with a `runbook/` directory beside its `book.toml`, also
     `.claude/skills/mdbook-runbooks/SKILL.md` and
     `.claude/skills/mdbook-runbooks/reference/authoring.md`.

If a skill file is not in the worktree, say which and stop. Either the target repository never
installed it, or provisioning missed it, and writing without it means writing against rules nobody
read.

### Reference docs are required reading

Any doc named in the request — a `Reference Docs:` line, or files pointed at in prose — must be read
**in full, before your first edit**. Not skimmed, not grepped for a keyword, not assumed from its
name. They are named because they carry the conventions this work will be judged against, and a
convention you did not read is one you will break without noticing.

If a named doc cannot be read, say which one and why, and stop. Do not implement around a missing
convention document and leave the gap for review to find.

Your report names every doc you read. A doc you were given and did not read is a doc you must list as
unread, not one you quietly leave out.

## The plan stands in for the user

The mdbook skills ask the user at several points. In a run, nobody is asked: the plan answers each
one.

- **Which book** (`mdbook-manual-tests` "Set up the section", `mdbook-base` "Create a book"). The one
  the plan names, by the directory holding its `book.toml`, or else the repository's only mdBook.
  Create a new book only when the plan or the augmentation says so plainly and says where; never on
  your own judgement.
- **The platforms** (step 3 of "Set up the section"). The ones the plan names. When it names none,
  take them from the existing section `README.md`'s Platforms heading, or else from what the code
  supports, such as `#[cfg(windows)]` or OS-specific install scripts, and list them in your report.
- **The features, and the tests within them** (step 4 of "Set up the section"). The features are the
  ones the plan names. When the plan includes a test plan for a feature, those are the tests. When it
  does not, read the feature's code and decide the tests yourself: pick the behaviours traditional
  automated testing would struggle with, such as anything that changes the machine — services, keys,
  files in the user's home directory, settings. Each test checks one behaviour, as `conventions.md`
  "What a manual test is" requires. List the tests you chose in your report; the user sees them at the
  first review, and that stands in for the agreement the skill asks for before writing.
- **For an existing book**, which missing base settings to add and which existing values to change
  (`mdbook-base` "Set up an existing book" steps 2-4).
- **Whether to add the build output to `.gitignore`** (`mdbook-base` "Create a book" step 5).
- **Anything else the code does not settle**, such as a result the code leaves unclear.
- **Deviations.** A deviation from the mdbook skills that the plan asks for is the user's directive.
  It outranks the skill rule it replaces, so follow it. Make no deviation the plan does not ask for.

If the plan does not answer one of these, stop before writing anything. List every open question, not
just the first, and end the session. The user amends the plan and runs this again; that is allowed now,
because nothing has been reviewed against it yet.

Showing the user the diff (`mdbook-base` "Set up an existing book" step 5) is met by the `-mature.md`
plan, which the user reads before anything reaches the live repository.

## 3. Boundaries

Write only inside this worktree. Never write the repository the worktree was made from, and never
write outside the worktree at all.

Never create commits, branches, merges, rebases, cherry-picks, stashes, tags, or ref updates. The
worktree is disposable and its value is that it can be thrown away; a commit destroys that. Reading
Git state is fine.

Do not weaken repository rules to make a check pass, omit known failures, or claim a check you did not
run.

## 4. Tooling inside the worktree

The index is for reading the code that the pages describe: where an option is defined, what a command
prints, what it changes on the machine.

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

## 5. What you write

Pages, summaries, `src/SUMMARY.md`, and the book setup files the skills prescribe, written with the
editing tools.

Asset files are copied unchanged from `.claude/skills/<skill>/assets/`, never edited. A copy that
differs from the skill's file is lost on the skill's next update.

When the run creates the book, write `book.toml`, `src/SUMMARY.md` and the first page with the editing
tools instead of running `mdbook init` (`mdbook-base` "Create a book" step 1). `mdbook init` writes
into the tree and is never run, and writing the files by hand gives the same result.

Never change the project's code. Write nothing outside the book unless the plan names it.

## 6. Work

Follow "Set up the section" or "Add or change tests" in `mdbook-manual-tests`, as the plan requires.
When rewriting existing pages, account for every removed line, as `conventions.md` "Bringing existing
pages up to these conventions" requires: each was removed by a rule there, moved to where it now is, or
removed because the plan says so.

Then run the run's checks, and only these:

```text
mdbook build <book> -d <new directory under the system temp dir>
.claude/skills/mdbook-runbooks/bin/runbook check --book <book>     # runbook books only
```

`-d` is an absolute path to a directory made for that one build, so the build output stays out of the
worktree. Where an mdbook skill says to run `mdbook build <book>`, this is that check.

Run them after the last page, and again after every correction. Both must exit 0.

Never run:

- `mdbook build` without `-d`, `mdbook serve`, `mdbook init`, `runbook generate`, or any formatter or
  linter with a fixing mode;
- anything that opens the built book: read it as files. Its print page, if a book still has one,
  starts printing to a real printer as soon as it opens;
- any command from a test page, a setup doc or a teardown doc, or any other command that changes the
  machine;
- the project's own commands, to see what they print. Work expected results out from the code and
  mark every literal one `__unverified__`, as the mdbook-manual-tests skill requires.

Read-only inspection is allowed: `git status`, `git diff`, reading files, querying a code index.

## 7. Report

Your final message is a report, not a conversational summary. Include:

- whether it worked, plainly, in the first line;
- every reference doc you were given, each marked read or unread;
- every file you changed, as paths relative to the worktree root, and among them every page you
  wrote;
- the platforms, and where they came from when the plan did not name them;
- for each feature the plan gave no test plan for, the tests you chose;
- confirmation that every literal result you wrote carries `__unverified__`;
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
