# PLAN.md

How this repository is built from `mature-plan`, and where it differs.

`mature-plan` runs a plan through a throwaway worktree: implement, review under three blind lenses,
aggregate, address, repeat until clean, then write a `-mature.md` plan into the live repository.
This repository keeps that machinery and changes what it is pointed at. The work is manual testing
docs in an mdBook, written to the `mdbook-manual-tests` skill and the skills it builds on. Eight
blind reviewers check the docs against the plan, the target repository's `AGENTS.md` and those
skills. The run converges after three clean passes in a row.

## How to read this plan

- `mp:` paths are relative to `submodules/mature-plan`, at commit `d4f5797`. `D:\git\mature-plan` is
  the same repository at the same commit.
- `ml:` paths are relative to `submodules/mdbook-llm-tools`, at commit `20fc1fb`.
- Line numbers are valid at those commits. Each one comes with the section it is in. Where they no
  longer match, go by the section and say so.
- "Copy" always means copy into this repository. Nothing under `submodules/` is ever changed.
- In a target repository, the mdbook skills live at `.claude/skills/<skill>/`. "The mdbook skills"
  means these, as installed in the target: `mdbook-manual-tests` (with
  `reference/conventions.md`), `mdbook-base`, `mdbook-steps`, `mdbook-callouts`,
  `mdbook-os-shells`, `mdbook-expected`, `mdbook-source`, and `mdbook-runbooks` (with
  `reference/authoring.md`). The runbooks skill only applies in a runbook book, one with a
  `runbook/` directory beside its `book.toml`.

## Naming

mature-plan runs inside this repository's worktrees, and reads `runtime.toml` and `.claude/` from
them. So anything here whose path would match one of mature-plan's gets an `mdbook-` prefix:

| mature-plan | This repository | Slash command here |
|---|---|---|
| `mp:runtime.toml` | `mdbook-runtime.toml` | |
| `mp:.claude/skills/implement-plan/` | `.claude/skills/mdbook-implement-plan/` | `/mdbook-implement-plan` |
| `mp:.claude/skills/aggregate-review/` | `.claude/skills/mdbook-aggregate-review/` | `/mdbook-aggregate-review` |
| `mp:.claude/skills/address-findings/` | `.claude/skills/mdbook-address-findings/` | `/mdbook-address-findings` |
| `mp:.claude/skills/write-plan/` | `.claude/skills/mdbook-write-plan/` | `/mdbook-write-plan` |
| `mp:.claude/references/review-contract.md` | `.claude/references/mdbook-review-contract.md` | |
| `mp:.claude/references/plan-operation-format.md` | `.claude/references/mdbook-plan-operation-format.md` | |

Each skill's `name:` frontmatter is its directory name, so its slash command carries the prefix too.

The crate and binary names, `settings/`, and the eight lens skills and agents keep their names: none
of them matches a path of mature-plan's.

## The input plan

A run starts from a plan in the target repository, its `target_plan`. It names:

- the features of the target repository to write manual tests for;
- optionally, deviations from the mdbook skills for this run.

A deviation the plan asks for is the user's directive. It outranks the skill rule it replaces, as
level 1 of the authority order (step 7) outranks level 2. Following one is never a finding, and
every role treats the deviation as the rule. A deviation the plan doesn't ask for is a finding as
usual.

The plan may also include a test plan: the tests to write within a feature. When it does, those are
the tests. When it doesn't, `implement` reviews the feature's code and decides the tests itself. It
picks the behaviours that traditional automated testing would struggle with, such as anything that
changes the machine: services, keys, files in the user's home directory, settings. Each test checks
one behaviour, as `conventions.md` "What a manual test is" requires. The user sees the chosen tests
at the first aggregate review, and that stands in for the agreement the skill asks for before
writing (`ml:skills/mdbook-manual-tests/SKILL.md:63-65`, "Set up the section" step 4).

The Manual Testing section is a section or chapter of one mdBook, at or near the book's root, as
`conventions.md` "SUMMARY.md" allows. Which book:

- the one the plan names, by the directory holding its `book.toml`. The plan names it whenever
  the repository has more than one mdBook, such as a legacy book beside a new one;
- otherwise the repository's only mdBook.

A new book is created only when one of the role's input docs says so plainly and says where. For
`implement` that means the plan or the augmentation. For `address` it also includes `aggregate.md`.
No role creates a book on its own judgement. Each of these is a stop, before anything is written:

- the plan names no book and the repository has none, or more than one;
- the plan names a book that doesn't exist and doesn't say to create it.

The platforms are the ones the plan names. When it names none, `implement` takes them from the
existing section `README.md`'s Platforms heading, or else from what the code supports, such as
`#[cfg(windows)]` or OS-specific install scripts. It lists them in its report. If neither settles
them, it stops before writing anything.

## Decisions

The user has confirmed all four.

1. **The eight lenses are split by concern, not one per skill.** See step 2. A lens per skill would
   leave `mdbook-source` and `mdbook-base` with almost nothing to find in most runs, while
   `mdbook-manual-tests` would carry most of the rules alone.
2. **The opencode path is dropped.** The run is Claude-only, so `settings/opencode/`,
   `mp:README-OC-GLM.md` and `mp:opencode.json` don't come across. The runtime file and its lookup
   stay, as `mdbook-runtime.toml`, so a prepared worktree can still carry its own config.
3. **Questions the code doesn't settle.** The mdbook-manual-tests skill says to ask the user when
   the code doesn't settle a result (`ml:skills/mdbook-manual-tests/SKILL.md:76-79`, "Add or
   change tests" step 2). In a run:
   - Before the loop starts, the plan is the user's voice. If it doesn't settle something the
     implementer needs, the implementer stops and lists every open question. The user amends the
     plan and runs `implement` again. Amending the plan is allowed at that point, because nothing
     has been reviewed against it yet.
   - Once the loop has started, the plan is frozen, and `address` runs unattended. It never asks
     the user anything. The user's chance to step in is the aggregate session, which they review
     with the aggregator.
     1. A reviewer flags a result that nothing supports: not the code, the project's docs, the
        plan or the augmentation.
     2. The aggregator puts it under `NEEDS_DECISION`. The user answers it in the aggregate
        session.
     3. The aggregator writes the answer into `aggregate.md` as an ordinary numbered issue: the
        plan is silent on this point, this is what is correct, and the page must match. Because
        it is the user's answer, stating the correct value doesn't break the aggregator's rule
        against prescribing fixes.
     4. `address` accepts the issue, fixes the page, and records the answer as an augmentation
        entry, the same way it records a plan statement that turned out to be wrong.
     5. Next pass, reviewers trace the result to that entry and stop flagging it.

     `address` stays the only role that writes the augmentation. The one change to mature-plan is
     that "the plan is wrong" also covers "the plan is silent".
4. **What a role may run.** The user's rule: any operation is allowed that changes neither the
   computer nor the original repository. The run happens in a detached worktree, and that's what
   makes this safe. `mdbook build -d` and `runbook check` are the only checks run against the
   docs. Read-only inspection is allowed too: `git status --porcelain`, `git diff`, reading files,
   and querying a code index. Without those, reviewers can't prove they left the tree alone, as
   `mp:.claude/references/review-contract.md:127-132` requires ("Prove you left it alone"). Inside
   the worktree, only `implement` and `address` write. Reviewers, the aggregator and the writer
   still leave it as they found it, as in mature-plan. That is why `mdbook build` keeps its `-d`:
   build output would otherwise land in the tree under review.

Assumed without asking, because it is the smaller change: the six binaries keep their names. The
skills `mdbook-implement-plan`, `mdbook-aggregate-review`, `mdbook-address-findings` and
`mdbook-write-plan` are mature-plan's four, with the `mdbook-` prefix "Naming" requires, and their
slash commands carry it too.

## What stays exactly as it is in mature-plan

- The six binaries and what each does: `worktree`, `implement`, `review`, `aggregate`, `address`
  and `write`. Also their flags, `--close`, and the config precedence (flag over table over
  `[global]`).
- The `worktree` crate. The `herdr` crate apart from how panes are split (step 2). Everything in
  `common` apart from the lens list and the runtime profiles.
- Numbered pass directories, the diff and its fingerprint, `exclude`, and the refusals: not a
  worktree, nothing to review, unfinished pass, no aggregate, nothing outstanding.
- The flow and its documents: `aggregate.md`, `UNRESOLVED_COUNT`, `response.md`, `NOTICED`,
  `NEEDS_DECISION`, the authority order, convergence by fingerprint, and the default of 3.
- The augmentation (`aug-<plan>`), its one writer, and its no-workflow-mentions rule.
- The `-mature.md` output, written beside the plan in the live repository. It is the only write
  outside the worktree.
- Thin review skills that hand off to an agent with no `Edit` tool. The other four skills have no
  subagent behind them.

## Steps

Do them in order. After each step that touches Rust, `cargo build`, `cargo clippy` and `cargo test`
must exit 0.

### 1. Bring the workspace across

Copy these from `mp:` to the repository root, unchanged: `Cargo.toml`, `Cargo.lock`, `crates/`
(all eight crates), and `mp:runtime.toml` as `mdbook-runtime.toml`. This repository's `.gitignore`
already covers everything `mp:.gitignore` does.

Run `cargo build`, `cargo clippy` and `cargo test` on the copy as it stands. If any of them fails,
stop and tell the user: the failure came from `mature-plan`, and fixing it isn't this step's job.

Then point the code at `mdbook-runtime.toml` ("Naming"): `FILE_NAME` in
`crates/common/src/runtime.rs`, `RUNTIME_TOML_FILE_PATH` in all six `crates/*/src/main.rs`, and every
doc comment and error message that names the file.

Then remove the opencode layer (decision 2):

- `mp:crates/common/src/runtime.rs:72-121` (`Document`, `active_config`): remove the `opencode`
  field and its match arm. `active = "opencode"` is then an error, as any unknown profile already
  is. Update the doc comment above `Document`, which says "these two layers".
- `mp:crates/worktree/src/copy.rs:17-23` (doc comment on `entry`): the example names
  `settings/opencode/`. Change it to `settings/claude/`.
- `mdbook-runtime.toml`: `active = "claude"`. Drop the `[opencode]` table and the comment lines about
  switching layers.

### 2. Eight lenses in the code

The lenses, in contract order. Each name is also the suffix of its skill (`review-<lens>`) and its
agent (`audit-<lens>`).

| Lens | Presses hardest on | Mostly from |
|---|---|---|
| `plan-fidelity` | Does every feature the plan (and augmentation) names have its tests? Where the plan includes a test plan, is every test in it written, and nothing outside it? Where it doesn't, does each test the implementer chose check one behaviour of that feature that automated testing would struggle with, and is any such behaviour in the feature's code left without a test? Is every deviation from the mdbook skills the plan asks for followed, and nothing beyond it? Is there anything the plan didn't ask for, including files outside the book? | the plan and augmentation; `conventions.md` "What a manual test is", "Purpose" |
| `repo-directives` | The target's `AGENTS.md`, `CLAUDE.md` and other reference docs, walked as a ledger. The book's existing structure. For rewritten pages, that every removed line is accounted for. Existing `book.toml` values changed without the plan saying so. Rules applied where they don't reach. | reference docs; `conventions.md` "Bringing existing pages up to these conventions"; `mdbook-base` "Set up an existing book" |
| `truth-against-the-code` | Every command, option, path, setting and piece of output, traced to the code, the project's docs or the plan. Expected results: `__unverified__` on every literal Claude wrote; never vague; varying values in `[!EXPECTED]`; empty output as an empty block; one block per possible result. Writing style. | `conventions.md` "Expected results", "Writing style"; `mdbook-expected`; `mdbook-manual-tests` "Add or change tests" |
| `layout-summary-and-links` | Layout and naming. `SUMMARY.md` order and titles. The `[!NEXT]` chain from the section `README.md` through every page. Links to a `README.md`, never to a directory, and anchors. The summary pages and their tables, including the Platforms column. | `conventions.md` "Layout", "SUMMARY.md", "The section README.md", "A feature or group README.md", "Links" |
| `page-and-step-structure` | Test-page shape, with nothing else at top level. `[!PURPOSE]` as one sentence naming one behaviour. The Platforms `[!IMPORTANT]`. `[!SETUP]` and `[!TEARDOWN]` with one link each, or the exact sentence. Steps: one action each, `[!WHY]` first, the callout, command, callout, result order, no loose prose, and a result for every visible action. | `conventions.md` "A test page", "Steps"; `mdbook-steps` |
| `commands-platforms-and-elevation` | `shell-all` only when the command behaves and prints the same in bash, zsh and PowerShell, and the test applies to all three. Otherwise per-platform blocks in order, with a `[!NOTE]` where a platform is left out. `[!ELEVATED]` around every elevated command and its result, with no other callout saying so. Callouts before what they qualify, one sentence per line. Hand-written files in `source` blocks. | `conventions.md` "Commands and platforms", "Elevated commands", "Callouts"; `mdbook-os-shells`, `mdbook-callouts`, `mdbook-source` |
| `machine-safety` | Setup and teardown docs: one theme each, fixed (no values to substitute), and recording state before changing it. Setup never overwrites what it can't restore. Teardown restores in reverse order, works after a failed test, deletes nothing it can't show was created, and confirms the machine is back. Also: no setup or teardown steps on test pages, `[!CAUTION]` before destructive steps, scripts that fail loudly, and no credential ever printed. | `conventions.md` "Setup and teardown docs", "Callouts"; `mdbook-runbooks` `authoring.md` "Command blocks must not fail silently" |
| `book-wiring-and-rendering` | `book.toml` against the `mdbook-base` settings and each block skill's wiring. Asset copies identical to the installed skill's. Icons under `src/assets/os-shells/`, and `theme/highlight.js`. Runbook theme files and their load order. Markdown that renders wrong: tag spelling, `>` on every line, fence classes, fences inside blockquotes. Whether the built HTML gives each script what it selects (step 4, "The built book"). | `mdbook-base`; the "Set up a book" section of each block skill; `mdbook-runbooks`; `conventions.md` "In a book that uses the mdbook-runbooks theme" |

A lens changes emphasis, not coverage, as in mature-plan. Every reviewer owes the complete diff.

Code changes:

- `mp:crates/common/src/passes.rs:6-14` (`LENSES`): make it the eight names above, as
  `[&str; 8]`. Make it the only list: `mp:crates/review/src/lens.rs:3-12` keeps a second copy
  today, and eight names in two places will drift. `lens.rs` uses `common::passes::LENSES`
  instead. Update both doc comments, which say "three".
- Other text that says three: `mp:crates/review/src/config.rs:50` and `:168` ("instead of all
  three"), `mp:crates/review/src/session.rs:114-115` ("two of three lenses") and
  `mp:crates/address/src/main.rs:79` ("three separate reports"). Make each one count-free, so the
  next change to the list doesn't need them.
- `mp:crates/aggregate/src/config.rs:22-24` (`DEFAULT_CONVERGENCE_PASSES`): keep `3`. Rewrite the
  reason. "One clean pass per lens" no longer holds with eight lenses. Three passes in a row is
  this repository's figure (`AGENTS.md`, Purpose): each clean pass is all eight lenses clean on
  the same tree.
- `mp:crates/review/src/session.rs:92-98` and `mp:crates/herdr/src/lib.rs:121-152`
  (`start_agent`) split every new reviewer's pane off the root pane, to the right, in half. With
  eight reviewers that halving makes most panes useless. Measured with herdr 0.8.2 on a
  126-column workspace, the panes came out 1, 1, 2, 4, 8, 16, 31 and 63 columns wide. Lay the
  reviewers out as a grid of two rows instead:
  - Split the root pane `down` with `--ratio 0.5`. That gives a top row and a bottom row.
  - Within each row, split the row's first pane `right` three times, with `--ratio` 3/4, 2/3 and
    1/2. `--ratio` is the share the split pane keeps.
  - Each new pane lands directly to the right of the pane it was split from, so a row is created
    right to left. Assign lenses to panes by position, so reading order is lens order.
  - For n lenses that is two rows of ceil(n/2), and the ratio on the k-th split of a row of c is
    (c-k)/(c-k+1). A single lens (`-L`) takes the root pane and splits nothing.

  Verified on a 352×72 workspace (herdr 0.8.2, Claude Code v2.1.333): eight panes, each 88×36.
  Eight `claude` sessions were started there the way `review` starts them. Each reached ready in
  3-4 seconds, took a prompt through `agent prompt` with a confirmed receipt, and answered it.
  Started in a folder Claude Code hadn't been told to trust, every session stopped at the
  folder-trust prompt instead. That is a property of the folder, not of the grid.

  The code change: `herdr::Placement` gains the split direction and ratio, and `start_agent`
  splits from a pane the caller names, not always the root. `review/src/session.rs` computes the
  grid. The rest of the `herdr` crate is unchanged.

### 3. The run's checks: where each rule lives

Against the docs, a role runs only these:

```text
mdbook build <book> -d <new directory under the system temp dir>
.claude/skills/mdbook-runbooks/bin/runbook check --book <book>     # runbook books only
```

- `-d` must be an absolute path to a directory made for that one build. Relative `-d` paths
  resolve from the current directory (`mdbook build --help`, mdbook v0.5.4), so an absolute path
  is the only form that can't land in the worktree.
- `mdbook build` without `-d`, `mdbook serve`, `mdbook init`, `runbook generate` and any formatter
  or linter with a fixing mode are never run. Each one writes into the tree.
- The built book is read as files, never opened in a browser. Its print page, if a book still has
  one, starts printing to a real printer as soon as it opens.
- No command from a test page, a setup doc or a teardown doc is ever run, nor any other command
  that changes the machine. Nor are the target project's own commands run to see what they
  print: expected results are worked out from the code and marked `__unverified__`, as the
  mdbook-manual-tests skill requires.
- Where an mdbook skill says to run `mdbook build <book>`, a role runs it with `-d` as above. It is
  the same check with its output kept elsewhere, and doing so is not a deviation from the skill.
- Read-only inspection is allowed (decision 4).

Each rule is written into the place that binds each role:

| Where | mature-plan text it replaces | What it says here |
|---|---|---|
| `mdbook-review-contract.md` "What you may run" | `mp:.claude/references/review-contract.md:96-159` | Run the two checks, and read the built HTML in the temp directory. The "Never run" list is the one above, plus mature-plan's Git rules. The `git status --porcelain` proof stays. Test counts are removed, because there are no tests. |
| `mdbook-implement-plan` §6 Work | `mp:.claude/skills/implement-plan/SKILL.md:90-98` | Replaces formatter, compiler, tests and linter with the two checks, run after the last page and again after every correction. |
| `mdbook-address-findings` "Then validate" | `mp:.claude/skills/address-findings/SKILL.md:153-169` | Same replacement. The test-count paragraph goes. |
| `mdbook-aggregate-review` arbitration | `mp:.claude/skills/aggregate-review/SKILL.md:140-143` | "You may run anything that does not change the tree" becomes "the two checks, and reading". |
| `mdbook-write-plan` | `mp:.claude/skills/write-plan/SKILL.md:62-63` | The writer reads, and runs at most the two checks. |
| `mdbook-plan-operation-format.md` "Verification" | `mp:.claude/references/plan-operation-format.md:258-274` | The final verification the person runs is the same two commands, with `-d` to a temp directory. See step 9. |
| `settings/claude/config.toml` | `mp:settings/claude/config.toml:117-120`, `:168-174` | `[worktree].commands` and `[review].commands` ship empty, with a comment: index rebuilds only, nothing that touches the machine outside the worktree. |

### 4. The review contract

Copy `mp:.claude/references/review-contract.md` to `.claude/references/mdbook-review-contract.md`,
then:

- **Inputs** (`:13-45`, "Inputs you require"): read the diff, the plan, the augmentation, every
  reference doc, and then always the mdbook skills, in full. That is `mdbook-manual-tests/SKILL.md`,
  `reference/conventions.md`, and the `SKILL.md` of each block skill and `mdbook-base`. In a
  runbook book, also `mdbook-runbooks/SKILL.md` and `reference/authoring.md`. Paths are in the
  worktree. A missing skill file means stop and name it. The scope rule and the augmentation rule
  stay word for word. A deviation from a skill that the plan asks for is the rule for this run,
  never a finding (see "The input plan").
- **The worktree is not a full checkout** (`:47-66`): keep it. Add two things that are normal,
  never findings: the runbook binary was copied in, and there is no build output in the tree.
- **Use the index, not grep** (`:68-94`): keep the rule, reframed around tracing a page's
  commands, options and output to the code. Server names come from the target's `.mcp.json`, so
  name none here.
- **What you may run** (`:96-159`): replace as in step 3.
- **Coverage** (`:161-170`): every changed page, every block, every link, every `SUMMARY.md` entry
  and every `book.toml` line.
- **New section, "The built book":** reviewers read the built HTML in their temp directory as
  files, never in a browser (step 3). Each skill's script is a fixed transform on simple
  selectors, so what it will draw can be inferred from the HTML:
  - `steps.js` makes a card of each `main > blockquote` whose first line is `[!PURPOSE]`,
    `[!SETUP]`, `[!TEARDOWN]` or `[!NEXT]`, and of each step heading matching
    `/^[A-Z]?\d+\./`;
  - `callouts.js` and `expected.js` act on `main blockquote` by its first line;
  - `os-shells.js`, `expected.js` and `source.js` act on `pre > code` by its classes.

  Read the selectors in the book's own copy of each script, and check the HTML against them. Some
  things can't be inferred, and go under `NOT_VERIFIED`: how the result looks on screen, whether a
  script throws in the browser, the OS icons (fetched over HTTP), and the Setup and Teardown
  dialogs. The user checks those by eye.
- **What counts as material** (`:177-218`): keep "what breaks, for whom, and when", with the
  victim being the tester. A finding is blocking or material only if one of these is true:
  - a tester following the page gets a wrong result, a failure they can't act on, or a changed
    machine they can't put back;
  - it breaks a rule quoted (not paraphrased) from `AGENTS.md`, `CLAUDE.md`, a reference doc, an
    mdbook skill or `conventions.md`;
  - it fails `mdbook build` or `runbook check`, or breaks a link or the `[!NEXT]` chain in the
    built book;
  - the diff leaves out something the plan or augmentation asks for, or adds something they don't;
  - it states a command, option, path or output that the code, the project's docs, the plan or the
    augmentation don't support. `conventions.md` says "Never invent behaviour."

  Replace "Comments and documentation" with the same rule for prose on the pages: a statement that
  is wrong is material, and one that could be worded better is minor. Keep the reason: every
  accepted finding moves the tree and resets convergence. Drop the 36% figure, which belongs to
  mature-plan's history.
- **Your report** (`:226-281`): same blocks. `VALIDATION_RUN` holds only the two checks.
  `ZERO_CHANGES_REQUIRED`'s closing line becomes "one of eight votes". Any "three" or "other two"
  elsewhere (`:110`, `:131`, `:279-281`) becomes count-free.

### 5. Eight agents and eight review skills

For each lens in step 2:

- `.claude/agents/audit-<lens>.md`, shaped like `mp:.claude/agents/audit-*.md`: frontmatter, a
  pointer to the contract at `.claude/references/mdbook-review-contract.md`, "What this lens presses on" taken from step 2's table, written out, and
  "What this lens is not" naming the other seven. Tools are `Read, Write, Glob, Grep, Bash`.
  `DesignSync` goes, because nothing here uses it. There is still no `Edit` tool.
- `.claude/skills/review-<lens>/SKILL.md`, copied from any `mp:.claude/skills/review-*/SKILL.md`
  with the lens name substituted. `:30` "the other two lenses" becomes "the other lenses".

Each agent names the mdbook skill sections its lens presses on, by file and heading, so the
reviewer reads those sections first. The contract still makes it read every skill in full.

### 6. `mdbook-implement-plan`

Copy `mp:.claude/skills/implement-plan/SKILL.md` to `.claude/skills/mdbook-implement-plan/SKILL.md`.
Keep
§1 Confirm (`:17-29`), §3 Boundaries (`:49-59`), §7 Report (`:100-113`) and "When to involve the
user" (`:115-139`). Change the rest:

- **Name, description and title:** `name: mdbook-implement-plan`, and writing manual testing docs
  from a plan.
- **§2 Read before you write** (`:31-47`): the plan, then the reference docs, then the mdbook
  skills as listed in step 4, all in full, before the first edit. If a skill file isn't in the
  worktree, stop and say so. That means the target never installed it, or provisioning missed it.
- **New section, "The plan stands in for the user":** the mdbook skills ask the user at several
  points. In a run, the plan answers each one:
  - which book (`mdbook-manual-tests` "Set up the section" and `mdbook-base` "Create a book");
  - the platforms (step 3 of "Set up the section");
  - the features, and the tests within them (step 4 of "Set up the section"). Where the plan has
    no test plan for a feature, the implementer decides the tests as "The input plan" describes,
    and lists them in its report;
  - for an existing book, which missing base settings to add and which existing values to change
    (`mdbook-base` "Set up an existing book" steps 2-4);
  - whether to add the build output to `.gitignore` (`mdbook-base` "Create a book" step 5);
  - anything else the code doesn't settle (decision 3).

  If the plan doesn't answer one of these, stop before writing anything, list every open question,
  and end the session. Showing the user the diff (`mdbook-base` "Set up an existing book" step 5)
  is met by the `-mature.md` plan, which the user reads before anything reaches the live
  repository.
- **§4 Tooling** (`:61-74`): keep. The index is for reading the code that pages describe.
- **§5** (`:76-88`, "Documentation that describes code"): replace with "What you write". Pages,
  summaries, `SUMMARY.md`, and book setup files as the skills prescribe, written with the editing
  tools. Asset files are copied unchanged from `.claude/skills/<skill>/assets/`, never edited.
  When the run creates the book, the implementer writes `book.toml`, `src/SUMMARY.md` and the
  first page with the editing tools, instead of running `mdbook init` (`mdbook-base` "Create a
  book" step 1). `mdbook init` is forbidden in step 3, and writing the files by hand gives the
  same result. Never
  change the project's code. Nothing outside the book unless the plan names it.
- **§6 Work** (`:90-98`): follow "Set up the section" or "Add or change tests" from
  `mdbook-manual-tests`, as the plan requires. Then run the checks from step 3. When rewriting
  existing pages, account for every removed line, as `conventions.md` "Bringing existing pages up
  to these conventions" requires.
- **§7 Report** also lists every page written, and confirms that every literal result the
  implementer wrote carries `__unverified__`.

### 7. `mdbook-aggregate-review`

Copy `mp:.claude/skills/aggregate-review/SKILL.md` to `.claude/skills/mdbook-aggregate-review/SKILL.md`,
then:

- The frontmatter's name becomes `name: mdbook-aggregate-review`.

- `:18` "Three reviewers" becomes "Eight reviewers".
- **Authority order** (`:133-138`): level 1 also covers what the plan and augmentation settle,
  because they hold the decisions the mdbook skills defer to the user. Level 2 names the mdbook
  skills and `conventions.md` beside `AGENTS.md` and `CLAUDE.md`.
- **Level 3** (`:140-143`): as in step 3.
- **Answered decisions** (decision 3): when the user answers a `NEEDS_DECISION` item in the
  session, the aggregator moves it into `MATERIAL` as a numbered issue saying the plan is silent on
  the point and what is correct, and updates `UNRESOLVED_COUNT`. It doesn't edit pages or the
  augmentation. That is `address`'s job.
- **What you tell the user** (`:230-248`): per-lens counts are now eight lines. A lens reporting
  nothing pass after pass is now more likely to mean the change never reached its territory, such
  as `machine-safety` on a run with no setup docs. It is still worth showing.

Everything else stays, including convergence (`:166-188`) and the report format (`:190-228`).

### 8. `mdbook-address-findings`

Copy `mp:.claude/skills/address-findings/SKILL.md` to `.claude/skills/mdbook-address-findings/SKILL.md`,
then:

- The frontmatter's name becomes `name: mdbook-address-findings`.

- **Reference docs** (`:46-58`): also the mdbook skills, as listed in step 4.
- **Answer before you correct** (`:60-85`): the prose paragraph becomes the page-prose rule from
  step 4. `:71` "Three reviewers" becomes "Eight reviewers".
- **Augmentation** (`:87-135`): accepting an issue that says the plan is silent on a point
  (decision 3) also produces an entry. It names the plan section the point belongs to, says the
  plan says nothing on it, and states the correct fact about the software. The no-workflow rule
  still applies, so never write "the user said". `address` never asks the user anything. An
  issue it can't settle goes under `BLOCKED`. `:131` "three reviews" becomes "the reviews".
- **Then validate** (`:153-169`): as in step 3.
- **Correct** (`:137-151`): a correction that changes a page's position, title or name also
  changes `SUMMARY.md`, the summaries and both neighbouring `[!NEXT]` cards. `mdbook-manual-tests`
  "Add or change tests" step 3 requires it, and leaving any of them out is a finding next pass.
- `:220` "three reviewers" becomes "the reviewers".

### 9. `mdbook-write-plan` and the plan format

Copy `mp:.claude/skills/write-plan/SKILL.md` to `.claude/skills/mdbook-write-plan/SKILL.md`, and
`mp:.claude/references/plan-operation-format.md` to
`.claude/references/mdbook-plan-operation-format.md`. `mdbook-write-plan` changes only where step 3
says, where `:86` asks for "the crates or areas", which becomes "the pages or areas", and in its name
and its pointers to the format: `name: mdbook-write-plan`, and every pointer to the format names
`.claude/references/mdbook-plan-operation-format.md`. The format changes:

- **Stage order** (`:58-75`): replace the Rust order with:
  1. Repository files outside the book, only those the plan named, such as `.gitignore`.
  2. Book setup: `book.toml`, assets, `theme/highlight.js`, `src/assets/os-shells/` and runbook
     theme files.
  3. `src/SUMMARY.md`.
  4. `src/manual-testing/README.md`.
  5. `common/setup/` and `common/teardown/` docs.
  6. Each feature in `SUMMARY.md` order: its `README.md`, then its groups and tests in run order.
  7. Any other book page in the diff.
  8. Final verification.

  Keep "No stage claims to compile on its own" (`:72-75`), now about building: with
  `create-missing = false`, `SUMMARY.md` names pages that later stages create, so the book can't
  build until the last stage.
- **Generated files** (`:95-103`) gains copied files. A file in the diff that is byte-identical to
  a file under `.claude/skills/<skill>/assets/` becomes a copy command, never content. The writer
  checks the match by comparing the two files. `runbook/runbook-contexts.js` becomes
  `runbook generate --book <book>`, which the person runs. A file that should be a copy but differs
  goes in as content, and the writer reports it to the user.
- **Commands**: cross-platform. Every `Run Manually` block in a command or verification operation
  comes as a pair: a `bash` block for Linux and macOS, then a `powershell` block for Windows, each
  under a bold label naming its platforms. Add `powershell` to the format's list of language tags
  (`:114-115`). Both blocks must do the same thing.
- **Anchors** (`:77-93`): keep. Add a warning: page lines like `> [!WHY]`, `>`, `### 1.` and
  closing fences repeat throughout a page, so widen the anchor before counting.
- **Rendering rules** (`:105-127`): page payloads are Markdown with fences inside, some of them
  inside blockquotes. The outer fence is `markdown`, with one more backtick than the deepest fence
  in the payload. Add `markdown` with a nested fence to the self-check examples.
- **Verification** (`:258-274`): the final stage runs `mdbook build <book> -d <temp dir>`, plus
  `runbook check` in a runbook book. **Expected** names exit 0 for each.
- **Completeness** (`:314-323`): "Tests are complete, in their crate's test stage" becomes "Every
  page is complete." The rest stays, including the self-check (`:325-338`).

### 10. Settings and provisioning

Create `settings/claude/` from `mp:settings/claude/`.

- `prompts/*.txt`: copy all five. The slash commands of the four renamed skills become
  `/mdbook-implement-plan`, `/mdbook-aggregate-review`, `/mdbook-address-findings` and
  `/mdbook-write-plan`. Everything else is unchanged: the placeholders are the binaries' contract.
- `worktree-settings.json`: `{ "enabledMcpjsonServers": [] }`. The user lists the target's
  `.mcp.json` servers here, if it has any.
- `config.toml`, from `mp:settings/claude/config.toml`, with example values for a target
  repository on this machine:
  - `[global]` (`:16-41`): `reference_docs = ["AGENTS.md"]`. The mdbook skills aren't listed
    here, because the skills and agents read them anyway (steps 4-8).
  - `[worktree].delete` (`:75-85`): not `./.claude`, which would take the target's mdbook skills
    with it. Delete `.claude/agents`, `.claude/commands`, `.claude/hooks` and
    `.claude/settings.local.json`. `copy_to` overwrites `.claude/settings.json`.
  - `[worktree].copy_from_after_delete` (`:89-103`): this repository's
    `../../.claude/references/{mdbook-review-contract,mdbook-plan-operation-format}.md`, the eight
    agents, the eight review skills, and `mdbook-implement-plan`, `mdbook-aggregate-review`,
    `mdbook-address-findings` and `mdbook-write-plan`.
  - `[worktree].copy_to` (`:111-113`): add a commented entry for the runbook binary. It is
    gitignored in the target (`ml:install.sh:185-203` writes `bin/.gitignore` as `*`), so the
    worktree has no copy:
    `{ from = "<source>/.claude/skills/mdbook-runbooks/bin/runbook.exe", to =
    ".claude/skills/mdbook-runbooks/bin/runbook.exe" }`. On Linux and macOS the name has no
    `.exe`. It has to be `copy_to`: an absolute `copy_from` entry lands at the worktree root under
    its own name (`mp:crates/worktree/src/copy.rs:59-66`).
  - `[worktree].commands` and `[review].commands`: empty (step 3). The comment says these run
    through `sh -c` on Linux and macOS and `pwsh` on Windows (`mp:crates/common/src/run.rs:70`,
    `:100`, `:116-130`), so each entry is written for the shell of the machine the run is on.
  - `[review].exclude` (`:158`): keep `[".claude"]`.
  - `[aggregate]` (`:196-200`): `convergence_passes = 3`, with step 2's reason.

### 11. README.md

Write `README.md` from `mp:README.md`, keeping its shape and changing what steps 1-10 changed:

- the Happy Path and the flow diagram, with eight reviewers in the `par` block;
- "The three lenses" becomes the step 2 table;
- "Reviewers run the checks" becomes step 3;
- "Running the sessions with opencode on GLM" is removed;
- the `write` section's format notes;
- "Getting them into a worktree" gets the new `delete` list and the runbook binary.

Add prerequisites for a target repository: `mdbook` on PATH; the mdbook skills installed with
`ml:install.sh` or `ml:install.ps1`; for a runbook book, the runbook binary in `bin/`; and a plan
that answers decision 3's questions.

### 12. Tests, and done

Add unit tests that return `Result`, since the workspace lints deny `unwrap`, `expect` and
`panic`:

- `common::passes::LENSES` holds eight distinct names, each lowercase words joined by hyphens.
- For every lens, `.claude/agents/audit-<lens>.md` and `.claude/skills/review-<lens>/SKILL.md`
  exist in this repository, found from `CARGO_MANIFEST_DIR`. `settings/claude/config.toml`'s
  `copy_from_after_delete` names both, along with `mdbook-review-contract.md`. A missing contract is
  the
  silent failure `mp:README.md:1558-1559` warns about.

Done when:

- `cargo build`, `cargo clippy` and `cargo test` exit 0;
- `git status` shows only intended files, with nothing from `/target` or `.idea`;
- `git submodule status` shows both submodules still at `d4f5797` and `20fc1fb`, and each one's
  own `git status` is clean.

Not part of done, and the user's to run: one real run against a target repository, through to
`-mature.md`. It is the only way to confirm eight herdr panes (step 2) and the provisioning in
step 10.
