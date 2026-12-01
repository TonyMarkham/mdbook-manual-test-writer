# mdbook-manual-test-writer

Six small CLIs that write manual testing docs for another repository in a throwaway git worktree of
it, and put them through a review loop before anything reaches the live repository.

Claude does not reliably follow a repository's `AGENTS.md` and the mdbook skills when it writes manual
testing docs. Here, Claude writes the docs from a plan, eight blind reviewers check them against the
plan, the target repository's `AGENTS.md` and the mdbook skills, and the findings are answered and
corrected until three passes in a row come back clean. That catches more of what it gets wrong, but
guarantees nothing. The result is a `-mature.md` plan in the target repository, which a person carries
out by hand.

The machinery is mature-plan's (`submodules/mature-plan`), pointed at manual testing docs instead of
code. `PLAN.md` says where the two differ.

- **`worktree`** builds the worktree: checks it out, copies in untracked tooling, deletes what should
  not be there, and runs setup commands.
- **`implement`** opens a [herdr](https://herdr.dev) workspace on that worktree and starts a session
  in it that writes the docs from the plan, with its opening prompt held in a file.
- **`review`** captures the complete diff of what was written and puts a fresh reviewer on it, one per
  audit lens, eight in all, each writing its report to a file.
- **`aggregate`** turns one pass's separate reports into a single ordered document, using earlier
  passes as history so a recurring finding can be seen as one.
- **`address`** answers those findings with evidence, then applies the corrections it accepted, then
  re-validates.
- **`write`** turns the settled tree into a guided plan a person executes by hand, written into the
  live repository so it outlives the worktree.

They are separate tools sharing one `config.toml`. `worktree` is useful on its own; the rest read the
`[worktree]` table of that same file, so they find the worktree without being told twice.

Because each session lands in a herdr workspace and outlives the command that started it, this scales
past one: a worktree per plan, an agent per worktree, all running at once.

## Build

```
cargo build --release
```

Binaries land at `target/release/{worktree,implement,review,aggregate,address,write}`.

All but `worktree` need `herdr` on your PATH with its server running. `herdr status` should say
`status: running`.

> ## Happy Path:
>
> Each step closes the previous stage's workspace before opening its own, so the sidebar holds one
> workspace at a time. Run each line only once the stage before it has actually finished — nothing
> here waits for anything.
>
>> ### 1. Worktree
>> ```bash
>> ./target/release/worktree
>> ```
>
>> ### 2. Implement
>> ```bash
>> ./target/release/implement
>> ```
>> `worktree` opens no workspace, so there is nothing to close first.
>
>> ### 3. Initial Review
>> ```bash
>> ./target/release/implement --close && ./target/release/review
>> ```
>
> ---
>
>> ### 4. Aggregate
>> ```bash
>> ./target/release/review --close && ./target/release/aggregate
>> ```
>
>> ### 5. Address
>> ```bash
>> ./target/release/aggregate --close && ./target/release/address
>> ```
>
>> ### 6. Review
>> ```bash
>> ./target/release/address --close && ./target/release/review
>> ```
>
>> ### 7. Loop to `4. Aggregate`
>> Until three passes in a row come back with nothing outstanding. Each clean pass is all eight lenses
>> finding nothing on the same tree.
>
> ---
>
>> ### 8. Write
>> ```bash
>> ./target/release/write
>> ```
>
>> ### 9. Cleanup
>> ```bash
>> ./target/release/write --close && ./target/release/worktree --remove
>> ```
>> The plan is in the live repository by now. Everything else goes with the tree.

## A target repository

The docs are written into another repository, the target. Before a run, it needs:

- `mdbook` on your PATH. The run's only checks are `mdbook build` and, in a runbook book,
  `runbook check`.
- The mdbook skills installed under `.claude/skills/` with `install.sh` or `install.ps1` from
  `submodules/mdbook-llm-tools`: `mdbook-manual-tests`, `mdbook-base`, `mdbook-steps`,
  `mdbook-callouts`, `mdbook-os-shells`, `mdbook-expected`, `mdbook-source` and `mdbook-runbooks`.
  Every role reads them from the worktree, and stops if one is missing. A target that gitignores
  `.claude/` has none in a worktree made from git, so `copy_to` brings its `.claude/skills/` in.
  See "Getting them into a worktree".
- For a runbook book, one with a `runbook/` directory beside its `book.toml`, the runbook binary in
  `.claude/skills/mdbook-runbooks/bin/`. The installer puts it there and gitignores it, so a worktree
  has no copy until `copy_to` brings one in. See "Getting them into a worktree".
- A plan, the run's `target_plan`, that answers what the mdbook skills would otherwise ask you.

### The plan

The plan names the features of the target repository to write manual tests for. It may also give:

- **the tests within a feature.** Then those are the tests. Without them, `implement` reads the
  feature's code and picks the behaviours automated testing would struggle with, such as anything
  that changes the machine, one behaviour per test. You see its choice at the first aggregate.
- **deviations from the mdbook skills** for this run. A deviation the plan asks for is your
  directive: every role treats it as the rule, and following it is never a finding.

The skills ask the user before writing, and in a run the implementer asks nobody, so the plan has to
settle each of these:

- **which book**, by the directory holding its `book.toml`, whenever the repository has more than one
  mdBook. Otherwise it is the repository's only one. A new book is created only when the plan says so
  plainly, and says where;
- **the platforms**: Linux, macOS, Windows, or some of them. Without them, `implement` takes them
  from the existing section `README.md`, or from what the code supports;
- **for an existing book**, which missing base settings to add and which existing `book.toml` values
  to change;
- **whether to ignore the book's build output** in `.gitignore`;
- **anything else the code does not settle**, such as a result the code leaves unclear.

When the plan leaves one of these open, `implement` stops before writing anything and lists every open
question. Amend the plan and run `implement` again. That is the only time the plan may change: nothing
has been reviewed against it yet. Once the loop starts it is frozen, and a result nothing supports
reaches you as a `NEEDS_DECISION` item in the aggregate session instead.

## The usual run

```
./target/release/worktree
./target/release/implement -t docs/plans/MT-1.md
# ... the session works ...
./target/release/review
# ... the eight reviewers finish ...
./target/release/aggregate
./target/release/address
# ... then review again, until a pass comes back clean
./target/release/write
```

`worktree` prepares the worktree from the config `mdbook-runtime.toml` names. `implement` opens a herdr
workspace there and starts a session asking for that plan, then returns your prompt — the session
keeps running under herdr. `review` reads the resulting diff and starts eight reviewers on it.
`aggregate` reads their eight reports and writes one list. `address` answers that list and corrects
what it accepted.

From there it is a loop: review the corrected tree, aggregate, address, again — until a pass comes
back with nothing outstanding. `write` then turns that settled tree into a plan in the live
repository, which is the only thing that survives the worktree.

**Nothing chains these automatically.** You decide when each stage is finished and run the next
yourself. That is deliberate: every handover is a point where a wrong "it's done" would waste the
stage after it.

When you are done with the tree:

```
./target/release/worktree --remove
```

Run `write` first. The worktree is thrown away; the plan is what you keep.

## Configuration

The run's config lives in `settings/claude/config.toml`, beside the prompt files and
`worktree-settings.json`. It carries the whole run: each tool reads `[global]` and its own table, and
ignores the rest, so no tool has to know more than its own share of the file. Which config file the
tools read at all is `mdbook-runtime.toml`'s business: its `active` line names the profile, and that
profile's table names the file. `claude` is the only profile, and any other `active` value is an
error. A prepared worktree may carry its own `mdbook-runtime.toml`, and when it does, that one wins.

**Why the `mdbook-` prefix.** mature-plan runs inside this repository's worktrees while it is being
built, and reads `runtime.toml` and `.claude/` from them. So anything here whose path would match one
of mature-plan's gets an `mdbook-` prefix: `mdbook-runtime.toml`, the `mdbook-implement-plan`,
`mdbook-aggregate-review`, `mdbook-address-findings` and `mdbook-write-plan` skills, and
`mdbook-review-contract.md` and `mdbook-plan-operation-format.md` in `.claude/references/`.

```toml
[global]
label_stub          = "MT-1"                              # start of every workspace name
target_plan         = "MT-1.md"                           # what the run is working from
reference_docs      = ["AGENTS.md"]                       # in place of <reference-docs>
reports             = ".review"                           # worktree-relative
dangerously_approve = true

[worktree]
source      = "D:/git/example-project"                    # the target repository
destination = "D:/temp/worktrees/2026-12-01-example-project-MT-1"  # every other tool's default directory

[implement]
prompt = "./prompts/implement-prompt.txt"                 # no suffix, so the label is "MT-1"

[review]
prompt       = "./prompts/review-prompt.txt"
label_suffix = "review"                                   # label becomes "MT-1 review"

[aggregate]
prompt       = "./prompts/aggregate-prompt.txt"
label_suffix = "aggregate"

[address]
prompt       = "./prompts/address-prompt.txt"
label_suffix = "address"

[write]
prompt       = "./prompts/write-prompt.txt"
label_suffix = "write"
```

`reference_docs` does not list the mdbook skills. The skills and agents read them from the worktree's
`.claude/skills/` anyway, in full, on every run.

**Precedence.** A flag on the command line beats the tool's own table, which beats `[global]`.

**Workspace names** come from `label_stub` plus the table's `label_suffix`, so one line names every
workspace in a run and they still sort apart in the herdr sidebar. A blank or missing suffix leaves
the stub alone, which is how `implement` gets the bare name. Setting `label` in a table names that
workspace outright and ignores both. With no `label_stub` anywhere, the worktree's own directory name
stands in for it.

**Moving to new work** is two lines: `label_stub` and `target_plan` in `[global]`. Moving to a new
worktree is one more: `[worktree].destination`.

**Names are checked.** A key a table does not recognise is an error rather than a silent no-op, so a
typo stops the run instead of quietly dropping a setting. `[worktree]` shares nothing with `[global]`:
it runs before there is a plan to name or a workspace to label.

## The flow

```mermaid
sequenceDiagram
    autonumber
    actor You
    participant W as worktree
    participant I as implement
    participant R as review
    participant G as aggregate
    participant A as address
    participant P as write
    participant H as herdr
    participant F as .review/NNN/
    participant S as source repo

    You->>W: worktree
    W->>W: check out, copy tooling in,<br/>delete, run setup commands

    You->>I: implement -t plan.md
    I->>H: workspace + mdbook-implement-plan skill
    H-->>You: session runs, you keep your prompt

    loop until N consecutive clean passes
        You->>R: review
        R->>R: reindex, then capture the<br/>complete diff from baseline
        R->>F: diff.patch + fingerprint
        R->>H: one workspace, a pane per lens

        par eight reviewers, blind to each other
            H->>F: plan-fidelity.md
        and
            H->>F: repo-directives.md
        and
            H->>F: truth-against-the-code.md
        and
            H->>F: layout-summary-and-links.md
        and
            H->>F: page-and-step-structure.md
        and
            H->>F: commands-platforms-and-elevation.md
        and
            H->>F: machine-safety.md
        and
            H->>F: book-wiring-and-rendering.md
        end

        You->>G: aggregate
        F-->>G: this pass's reports + earlier passes
        G->>F: aggregate.md<br/>(one numbered issue list, UNRESOLVED_COUNT)
        G-->>You: per-lens counts, arbitration, convergence

        alt findings outstanding
            You->>A: address
            F-->>A: aggregate.md only
            A->>H: workspace, session runs /mdbook-address-findings
            H->>H: answer each finding, correct<br/>what was accepted, re-validate
            A->>F: response.md
        else nothing outstanding
            Note over You,F: pass counts toward convergence
        end
    end

    You->>P: write
    F-->>P: diff.patch only
    P->>H: workspace, session runs /mdbook-write-plan
    H->>S: MT-1-mature.md

    You->>W: worktree --remove
```

Four things the diagram is meant to make obvious.

**Every arrow from `You` is a command you typed.** No stage starts itself.

**The stages never talk to each other.** They talk to `.review/NNN/`. `aggregate` reads what `review`
wrote; `address` reads what `aggregate` wrote. Each handover is a file you can open, which is why a
wrong answer is findable rather than merely suspected.

**The `par` block is the shape that matters.** Eight reviewers on the same diff at once, none of them
able to see another's report — not by instruction, but because there is no path between them.

**Only `write` draws an arrow out to the source repo.** Everything else stays inside a tree you are
going to delete. That single arrow is the deliverable, and it is why `write` runs before `--remove`.

---

> ## `worktree`
>
> Reads the `[worktree]` table of `config.toml`. Every setting has a flag except `copy_to`, and the
> flag wins. Nothing here is inherited from `[global]`: this runs before there is a plan to name or a
> workspace to label.
>
> ```toml
> [worktree]
>
> source      = "D:/git/example-project"          # the target repository
> destination = "D:/temp/worktrees/2026-12-01-example-project-MT-1" # where the worktree goes
>
> # branch      = "my-feature"   # optional; without it the worktree is detached
> # start_point = "main"         # optional; defaults to the repo's current HEAD
>
> copy_from = [                                    # copied in, each under its own name
>     "D:/git/example-project/.soul",
> ]
>
> delete = [".soul/index.db"]                      # removed from the worktree
>
> copy_from_after_delete = [                       # copied in after the deletes
>     "../../.claude/skills/mdbook-implement-plan/SKILL.md",
> ]
>
> copy_to = [                                      # copied in under a name you choose
>     { from = "./worktree-settings.json", to = ".claude/settings.json" },
> ]
>
> # commands = ["./.soul/indexer index"]           # run last, in the worktree
> ```
>
> Steps run in that order: **create → copy_from → delete → copy_from_after_delete → copy_to →
> commands**. Any failure stops the run, and the later steps never start.
>
> | Flag | Setting |
> |---|---|
> | `-r, --remove` | remove the destination worktree instead of creating one |
> | `-s, --source` | `source` |
> | `-d, --destination` | `destination` |
> | `-b, --branch` | `branch` |
> | `-p, --start-point` | `start_point` |
> | `-f, --copy-from` | `copy_from`, repeatable |
> | `-x, --delete` | `delete`, repeatable |
> | `-a, --copy-from-after-delete` | `copy_from_after_delete`, repeatable |
> | `-e, --command` | `commands`, repeatable |
>
> A list flag replaces the whole list from the config, it does not add to it.
>
> ### Things worth knowing
>
> **No branch unless you ask for one.** Without `branch`, the worktree is created detached. Nothing is
> left behind in the source repo when you delete the tree.
>
> **Nothing builds into the worktree.** Every book build goes to a new directory under the system
> temp directory, so the tree grows only by what the sessions write. Outside `/tmp`, nothing sweeps an
> abandoned tree away, so `worktree --remove` is the cleanup.
>
> **Stale registrations are pruned first.** If a worktree's folder was deleted from under git, the old
> worktree is still registered and would block a rerun. `worktree` clears those before creating, and only ever
> drops registrations whose folders are already gone.
>
> **Copy entries can be files or directories.** A relative entry keeps its folders, so
> `./.claude/settings.json` lands at `<worktree>/.claude/settings.json`. An absolute entry lands at the
> root under its own name. Existing files are overwritten either way. Relative entries are measured
> from `config.toml`; relative flags are measured from your shell.
>
> **Deletes take files or folders,** folders with everything inside them. Missing paths are ignored, so
> the list is safe to over-specify. Paths that climb out of the worktree with `..`, or start with `/`,
> are refused.
>
> **`--remove` forces.** It runs `git worktree remove --force`, so uncommitted work in that tree is
> discarded. Without the force, git refuses on a dirty tree and the flag would be useless.
>
> ### `copy_to`, for files and folders that must be born in the worktree
>
> `copy_from` mirrors a relative path or uses a file's own name. Neither can rename, and some files
> have to land somewhere they cannot live here. `from` may be a file or a folder. A folder's contents
> merge into whatever is already at `to`, overwriting files of the same name.
>
> ```toml
> copy_to = [
>     { from = "./worktree-settings.json", to = ".claude/settings.json" },
> ]
> ```
>
> `from` is read relative to `config.toml`; `to` is relative to the worktree root and must stay
> inside it — `..` and absolute paths are refused. It runs alongside `copy_from_after_delete`, so it
> survives a `delete` entry for the same directory.
>
> The case it was built for: the worktree needs a `.claude/settings.json` enabling the target
> repository's MCP servers. That file cannot live in this repo's own `.claude/` — this repository has
> no `.mcp.json`, so enabling those servers here would have Claude Code try to start binaries that do
> not exist and break your working session. Keeping the template in `settings/claude/` as plain JSON
> means nothing reads it locally, and `copy_to` puts it where it is meant to take effect. It overwrites
> the target's own `.claude/settings.json` in the worktree.
>
> The other case is the runbook binary. The mdbook installer gitignores it in the target, so the
> worktree has no copy, and a runbook book cannot run `runbook check` without one. An absolute
> `copy_from` entry would land at the worktree root under its own name, so it has to be `copy_to`:
>
> ```toml
> copy_to = [
>     { from = "./worktree-settings.json", to = ".claude/settings.json" },
>     { from = "D:/git/example-project/.claude/skills/mdbook-runbooks/bin/runbook.exe", to = ".claude/skills/mdbook-runbooks/bin/runbook.exe" },
> ]
> ```
>
> On Linux and macOS the binary's name has no `.exe`.
>
> A target that gitignores all of `.claude/` has no mdbook skills in a worktree made from git, and
> every role stops without them. Copy its whole `.claude/skills/` in instead, which brings the runbook
> binary with it:
>
> ```toml
> copy_to = [
>     { from = "./worktree-settings.json", to = ".claude/settings.json" },
>     { from = "D:/git/example-project/.claude/skills", to = ".claude/skills" },
> ]
> ```
>
> This is the one setting with no command line flag. `--copy-to from:to` needs a separator that cannot
> appear in a path, and there is not one.

---

> ## `implement`
>
> Reads the `[implement]` table of `config.toml`, falling back to `[global]`. Every setting also has a
> flag, and the flag wins.
>
> ```toml
> [implement]
>
> prompt = "./prompts/implement-prompt.txt"   # file holding the opening message
>
> # label_suffix = ""                     # none, so this gets the bare label_stub
> # target_plan = "docs/plans/MT-1.md"   # swapped in for <plan-path>; usually [global]
> # reference_docs = ["AGENTS.md"]        # in place of <reference-docs>; usually [global]
> # directory   = "/tmp/..."              # defaults to [worktree].destination
> # label       = "MT-1"                  # names the workspace outright, stub and suffix ignored
> # program     = "claude"                # what to start
> # args        = ["--permission-mode", "acceptEdits"]  # passed before the prompt
> # dangerously_approve = true            # skip every permission check; usually [global]
> ```
>
> | Flag | Setting |
> |---|---|
> | `--close` | close the session's workspace instead of starting one |
> | `-p, --prompt` | `prompt` |
> | `-t, --target-plan` | `target_plan` |
> | `-r, --reference-doc` | `reference_docs`, repeatable |
> | `-d, --directory` | `directory` |
> | `-l, --label` | `label` |
> | `-x, --program` | `program` |
> | `-a, --arg` | `args`, repeatable |
> | `--dangerously-approve` | `dangerously_approve = true` |
> | `--no-dangerously-approve` | `dangerously_approve = false` |
>
> ### Where the config comes from
>
> 1. `mdbook-runtime.toml` inside the worktree the active config names, if that file is there.
> 2. Otherwise the config the `active` profile of `./mdbook-runtime.toml` names.
>
> That first step lets a prepared worktree carry its own instructions. For it, the tool reads only
> `[worktree].destination` out of the config `./mdbook-runtime.toml` names and ignores everything else, and
> treats a missing or unreadable one as "no worktree", falling back to this directory.
>
> It prints which config it used and where it is starting, then the workspace it landed in.
>
> ### The prompt file
>
> The prompt file is a template you keep. Two settings fill placeholders in it, **in memory only** —
> the file on disk is never written.
>
> ```
> /mdbook-implement-plan <plan-path>
> Reference Docs: <reference-docs>
> ```
>
> | Placeholder | Filled by | Becomes |
> |---|---|---|
> | `<plan-path>` | `target_plan` | the path, as written |
> | `<reference-docs>` | `reference_docs` | the paths joined with `, ` |
>
> With `-t docs/plans/MT-1.md -r AGENTS.md -r docs/conventions.md`, the session opens with:
>
> ```
> /mdbook-implement-plan docs/plans/MT-1.md
> Reference Docs: AGENTS.md, docs/conventions.md
> ```
>
> Setting either one when its placeholder is not in the prompt is an error, rather than silently
> dropping it and opening a session that asks what you meant.
>
> **They differ when left unset.** An unset `target_plan` leaves `<plan-path>` alone. An empty
> `reference_docs` removes the whole line holding `<reference-docs>`, because replacing just the
> placeholder would leave a bare `Reference Docs:` behind — a question the session cannot answer.
>
> Both are passed through exactly as written, unlike every other path in these configs. The session
> reads them from the worktree it starts in, not from here.
>
> ### It runs the session in herdr
>
> `implement` does not take over your terminal. It asks herdr for a workspace on the worktree, starts
> the session inside it, prints where it went, and returns:
>
> ```
> config settings/claude/config.toml, starting in D:/temp/worktrees/2026-12-01-example-project-MT-1
> started in herdr workspace wK (wK:p1)
> ```
>
> Two herdr calls do it: `workspace create --cwd <worktree> --label <label> --focus`, then
> `agent start <name> --kind claude --pane <root-pane-id> -- [args]`, followed by
> `agent prompt <name> <prompt>`. The session is an ordinary
> interactive one, so permission prompts work normally — you answer them in that workspace.
>
> Since the session belongs to the herdr server rather than to `implement`, you can start several and
> leave them running. The sidebar shows which ones are blocked, working, or done.
>
> **Agent names have to be unique across the whole herdr server.** The agent is named after the
> workspace label normalized to herdr's lowercase agent-name format, and when that name is already
> taken the workspace id is appended, giving `mt-1-wr`. Two runs sharing a label will not collide.
>
> **A failed start cleans up after itself.** The workspace is created before the agent, so if the
> agent cannot start, the empty workspace is closed rather than left in your sidebar.
>
> This does not belong in `worktree`'s `commands` list. Those run unattended while `worktree` waits on
> them, and they are meant for setup, not for handing work off.
>
> ### What the session does
>
> `/mdbook-implement-plan` writes the manual testing docs from the plan, following the `mdbook-manual-tests`
> skill's "Set up the section" or "Add or change tests", whichever the plan calls for. It reads the
> plan, the reference docs and every mdbook skill in full before the first edit, and stops if a skill
> file is missing from the worktree.
>
> The skills ask the user at several points. In a run the plan answers each one, and where it does not,
> the session stops before writing anything and lists every open question (see "The plan").
>
> It writes pages, summaries, `SUMMARY.md` and the book setup files the skills prescribe, and copies
> asset files unchanged from `.claude/skills/<skill>/assets/`. A new book's `book.toml`,
> `src/SUMMARY.md` and first page are written by hand rather than with `mdbook init`. It never changes
> the project's code, and touches nothing outside the book unless the plan names it.
>
> Its report lists every page written, the platforms and, where the plan had no test plan, the tests
> it chose, and confirms that every literal result it wrote carries `__unverified__`.
>
> ### Skipping permission checks
>
> `dangerously_approve = true`, or `--dangerously-approve`, prepends
> `--dangerously-skip-permissions` to what the session is started with:
>
> ```
> claude --dangerously-skip-permissions --permission-mode acceptEdits <prompt>
> ```
>
> It goes before the configured `args`, so an explicit `--permission-mode` there still comes later and
> wins.
>
> Unlike every other setting, this one has a flag in each direction. `--no-dangerously-approve` turns
> it off for a single run without editing the config, because the run you want to watch closely is
> exactly the one where reaching for the config file is too much friction.
>
> | `dangerously_approve` | flag | result |
> |---|---|---|
> | unset | none | checks on |
> | `true` | none | checks off |
> | `true` | `--no-dangerously-approve` | checks on |
> | `false` | `--dangerously-approve` | checks off |
>
> **What this actually gives away.** The session gets unchecked file writes and command execution. The
> worktree being disposable covers the worktree — it does not cover anything else the session can
> reach, which is everything your user account can reach. It is not a sandbox.

---

> ## `review`
>
> Reads the `[review]` table of `config.toml`, with the same `[global]` fallback, config lookup and
> flag-beats-config rule as `implement`.
>
> ```toml
> [review]
>
> prompt = "./prompts/review-prompt.txt"        # opening prompt for each reviewer
> label_suffix = "review"               # -> "<label_stub> review"
>
> # target_plan = "MT-1.md"             # what was being implemented; usually [global]
> # reference_docs = ["AGENTS.md"]      # in place of <reference-docs>; usually [global]
> # directory   = "/tmp/..."            # defaults to [worktree].destination
> # reports     = ".review"             # worktree-relative; usually [global]
> # exclude     = [".claude"]           # kept out of the diff entirely
> # commands    = ["./.soul/indexer index"]  # run before any reviewer starts
> # label       = "MT-1 review"         # names the workspace outright
> # program     = "claude"              # what to start
> # args        = ["--agent", "plan-reviewer"]
> # dangerously_approve = true          # skip every permission check; usually [global]
> ```
>
> | Flag | Setting |
> |---|---|
> | `--close` | close the review workspace instead of starting one |
> | `-p, --prompt` | `prompt` |
> | `-t, --target-plan` | `target_plan` |
> | `-r, --reference-doc` | `reference_docs`, repeatable |
> | `-d, --directory` | `directory` |
> | `-o, --reports` | `reports` |
> | `-e, --exclude` | `exclude`, repeatable |
> | `-C, --command` | `commands`, repeatable |
> | `-L, --lens` | run one lens instead of all of them |
> | `-l, --label` | `label` |
> | `-x, --program` | `program` |
> | `-a, --arg` | `args`, repeatable |
> | `--dangerously-approve` | `dangerously_approve = true` |
> | `--no-dangerously-approve` | `dangerously_approve = false` |
>
> ### What a run does
>
> 1. Refuses unless the target is a linked worktree. Reviewing the live repository would be reviewing
>    work that cannot be thrown away, which is the assumption everything here rests on.
> 2. Runs `commands` in the worktree.
> 3. Claims the next numbered pass directory under the reports root.
> 4. Writes the complete diff from the worktree's checked-out commit to its current state, covering
>    modified, added, and deleted files.
> 5. Opens one herdr workspace with a pane per lens, and starts a fresh reviewer in each.
>
> ### A grid of panes
>
> Eight reviewers do not fit side by side. Splitting each new pane off the last, in half, leaves most
> of them a few columns wide, so the panes are laid out as two rows instead, read left to right and
> top to bottom in lens order:
>
> - the first lens takes the workspace's own pane, and that pane is split `down` at `--ratio 0.5`;
> - within each row, the row's first pane is split `right` once for each further pane, at `--ratio`
>   3/4, 2/3 and 1/2 for a row of four. `--ratio` is the share the split pane keeps, and each new pane
>   lands directly to its right, so a row is made right to left and every pane ends up the same width.
>
> For `n` lenses that is two rows of `ceil(n/2)`, and the `k`-th split of a row of `c` keeps
> `(c-k)/(c-k+1)`. A single lens (`-L`) takes the workspace's pane and splits nothing.
>
> ### `commands`, and why they run first
>
> The reviewers are told to query the code index, where the target has one, when they trace a page's
> commands to the code. An index describing the wrong tree is worse than grep, so it gets rebuilt
> before they start:
>
> ```toml
> commands = [
>     "./.soul/indexer index",
> ]
> ```
>
> The list ships empty. It is for index rebuilds only, and nothing that touches the machine outside
> the worktree.
>
> `[worktree].commands` runs the same list when the tree is made, which is what the implementer works
> against. By the time the implementer is finished, that index describes the tree as it was *before*
> the change. Two runs at two points in time, and the review needs the later one.
>
> They run in the worktree through `sh -c` on Linux and macOS and `pwsh` on Windows, so each entry is
> written for the shell of the machine the run is on. They run in order, and the first failure stops
> everything after it.
> Output is not captured, so a long index build shows its progress instead of going quiet.
>
> **Before the diff**, so the snapshot and the tree the reviewers inspect are the same state.
> Reindexing afterwards would leave the diff describing a tree that no longer matches.
>
> **Before the pass directory is claimed**, so a failed setup leaves nothing behind — no empty pass, no
> herdr workspace, and none of the later commands run.
>
> Whatever these write should be gitignored, or it lands in the diff as change the implementer did not
> make.
>
> ### The eight lenses
>
> | Lens | Presses hardest on | Mostly from |
> |---|---|---|
> | `plan-fidelity` | Does every feature the plan (and augmentation) names have its tests? Where the plan includes a test plan, is every test in it written, and nothing outside it? Where it doesn't, does each test the implementer chose check one behaviour of that feature that automated testing would struggle with, and is any such behaviour in the feature's code left without a test? Is every deviation from the mdbook skills the plan asks for followed, and nothing beyond it? Is there anything the plan didn't ask for, including files outside the book? | the plan and augmentation; `conventions.md` "What a manual test is", "Purpose" |
> | `repo-directives` | The target's `AGENTS.md`, `CLAUDE.md` and other reference docs, walked as a ledger. The book's existing structure. For rewritten pages, that every removed line is accounted for. Existing `book.toml` values changed without the plan saying so. Rules applied where they don't reach. | reference docs; `conventions.md` "Bringing existing pages up to these conventions"; `mdbook-base` "Set up an existing book" |
> | `truth-against-the-code` | Every command, option, path, setting and piece of output, traced to the code, the project's docs or the plan. Expected results: `__unverified__` on every literal Claude wrote; never vague; varying values in `[!EXPECTED]`; empty output as an empty block; one block per possible result. Writing style. | `conventions.md` "Expected results", "Writing style"; `mdbook-expected`; `mdbook-manual-tests` "Add or change tests" |
> | `layout-summary-and-links` | Layout and naming. `SUMMARY.md` order and titles. The `[!NEXT]` chain from the section `README.md` through every page. Links to a `README.md`, never to a directory, and anchors. The summary pages and their tables, including the Platforms column. | `conventions.md` "Layout", "SUMMARY.md", "The section README.md", "A feature or group README.md", "Links" |
> | `page-and-step-structure` | Test-page shape, with nothing else at top level. `[!PURPOSE]` as one sentence naming one behaviour. The Platforms `[!IMPORTANT]`. `[!SETUP]` and `[!TEARDOWN]` with one link each, or the exact sentence. Steps: one action each, `[!WHY]` first, the callout, command, callout, result order, no loose prose, and a result for every visible action. | `conventions.md` "A test page", "Steps"; `mdbook-steps` |
> | `commands-platforms-and-elevation` | `shell-all` only when the command behaves and prints the same in bash, zsh and PowerShell, and the test applies to all three. Otherwise per-platform blocks in order, with a `[!NOTE]` where a platform is left out. `[!ELEVATED]` around every elevated command and its result, with no other callout saying so. Callouts before what they qualify, one sentence per line. Hand-written files in `source` blocks. | `conventions.md` "Commands and platforms", "Elevated commands", "Callouts"; `mdbook-os-shells`, `mdbook-callouts`, `mdbook-source` |
> | `machine-safety` | Setup and teardown docs: one theme each, fixed (no values to substitute), and recording state before changing it. Setup never overwrites what it can't restore. Teardown restores in reverse order, works after a failed test, deletes nothing it can't show was created, and confirms the machine is back. Also: no setup or teardown steps on test pages, `[!CAUTION]` before destructive steps, scripts that fail loudly, and no credential ever printed. | `conventions.md` "Setup and teardown docs", "Callouts"; `mdbook-runbooks` `authoring.md` "Command blocks must not fail silently" |
> | `book-wiring-and-rendering` | `book.toml` against the `mdbook-base` settings and each block skill's wiring. Asset copies identical to the installed skill's. Icons under `src/assets/os-shells/`, and `theme/highlight.js`. Runbook theme files and their load order. Markdown that renders wrong: tag spelling, `>` on every line, fence classes, fences inside blockquotes. Whether the built HTML gives each script what it selects. | `mdbook-base`; the "Set up a book" section of each block skill; `mdbook-runbooks`; `conventions.md` "In a book that uses the mdbook-runbooks theme" |
>
> The lenses are split by concern, not one per skill. A lens per skill would leave `mdbook-source` and
> `mdbook-base` with almost nothing to find in most runs, while `mdbook-manual-tests` would carry most
> of the rules alone.
>
> A lens changes emphasis, not coverage: every reviewer still owes the complete diff. They run at once
> because no reviewer may be shown another's findings — being blind to each other is the point, not a
> limitation.
>
> `-L <lens>` runs one. An unrecognised name is an error rather than a lens the reviewer would invent.
>
> ### Reviewers run the checks
>
> The rule is not read-only. It is **leave the tree exactly as you found it**. The run happens in a
> detached worktree, so any operation that changes neither the computer nor the original repository is
> allowed: `git status --porcelain`, `git diff`, reading files, querying a code index.
>
> Against the docs there are two checks, and only two:
>
> ```text
> mdbook build <book> -d <new directory under the system temp dir>
> .claude/skills/mdbook-runbooks/bin/runbook check --book <book>     # runbook books only
> ```
>
> `-d` is an absolute path to a directory made for that one build. A relative one resolves from the
> current directory, so only an absolute path is sure to keep the build output out of the tree under
> review. Where an mdbook skill says to run `mdbook build <book>`, this is that check, with its output
> kept elsewhere. The built HTML is then read as files, never opened in a browser: the print page of a
> book that still has one starts printing to a real printer as soon as it opens.
>
> No role ever runs `mdbook build` without `-d`, `mdbook serve`, `mdbook init`, `runbook generate`, or
> a formatter or linter with a fixing mode. Each one writes into the tree. Nor does any role run a
> command from a test page, a setup doc or a teardown doc, or anything else that changes the machine,
> or the target project's own commands to see what they print. Expected results are worked out from
> the code and marked `__unverified__`.
>
> **They prove it.** `git status --porcelain` before starting and again before writing the report.
> Anything that appeared is theirs to undo and declare.
>
> Inside the worktree, only `implement` and `address` write. Each of these rules is written into the
> place that binds each role: the review contract, `mdbook-implement-plan`, `mdbook-address-findings`,
> `mdbook-aggregate-review`, `mdbook-write-plan`, `mdbook-plan-operation-format.md`, and the empty `commands` lists in
> `settings/claude/config.toml`.
>
> ### One prompt template, eight prompts
>
> `review-prompt.txt` is a single file. `<lens>` substitutes into the **command name**, so one template
> produces eight different opening prompts:
>
> ```
> /review-<lens> <diff-path> <report-path>
>
> Worktree under review: <worktree-path>
> Baseline tree: <baseline-tree>
> Plan: <plan-path>
> Reference Docs: <reference-docs>
> ```
>
> becomes `/review-truth-against-the-code /tmp/.../diff.patch /tmp/.../truth-against-the-code.md`
> and the same for the other seven.
>
> One file is enough because everything lens-specific lives elsewhere — the skill holds the handoff,
> the agent holds what that lens presses on. The prompt carries only what is identical across all of
> them. Eight templates would be eight copies differing by one token, and they would drift.
>
> The lens names in `common::passes::LENSES` are the skill-name suffixes, so the binary's typo check is
> also checking that the slash command exists. That list is the only one: `review` starts a reviewer
> per entry, and `aggregate` uses the same list to tell a finished pass from one still being written.

> ### One directory per pass
>
> Every run writes into its own numbered directory, so a review loop leaves a history rather than
> overwriting itself:
>
> ```
> <worktree>/.review/001/diff.patch
>                        plan-fidelity.md
>                        repo-directives.md
>                        ...
>                        book-wiring-and-rendering.md
>                   /002/...
>                   /003/...
> ```
>
> **The diff is captured per pass, not shared.** That is what makes the history readable later: "what
> did pass 2 actually see" has an answer, so a finding that reappears in pass 5 can be checked against
> whether the code changed in between.
>
> **The numbers auto-increment off the directories themselves.** No counter file — each run reads the
> root, takes the highest name that parses as an integer, and adds one. So deleting a middle pass
> preserves the gap rather than backfilling it, deleting the *last* pass means the next run reuses that
> number, and a non-numeric directory alongside them (`aggregate/`, `notes/`) is ignored.
>
> Padded to three digits because plain integers sort `10` before `2`, which would scramble the history
> for anything reading the directory in order.
>
> ### Reports live in the worktree
>
> The reports root defaults to `.review/` **inside** the worktree, and the diff excludes the whole
> root — every pass, not just the current one. Without that, pass 2 would review pass 1's reports.
> Whatever consumes the finished tree should ignore changes under `.review/`.
>
> `reports` is measured from the **worktree root**, not from `config.toml` and not from your shell.
> That holds for `-o` too, which makes it the odd one out among the path flags. A path naming a place
> inside the tree under review has only one sensible anchor, and having the flag and the config key
> mean different things would be worse than the inconsistency.
>
> Nothing prunes old passes. A long loop accumulates a full diff per pass, though it all sits inside a
> tree you are going to delete.
>
> ### `exclude`, and why `.gitignore` will not do
>
> A worktree carries scaffolding that was never part of the work. `[worktree].delete` removes the
> target's `.claude/agents`, `.claude/commands`, `.claude/hooks` and `.claude/settings.local.json`, and
> the agents and skills are copied in, so a raw diff of the prepared tree opens with a pile of deleted
> tooling files and a pile of new ones. On mature-plan's first real run that was **23 entries** — 13
> deletions, 9 additions and a modification — enough to dominate a report before the actual change
> was reached.
>
> ```toml
> exclude = [".claude"]
> ```
>
> Paths are relative to the worktree root, and `-e` repeats.
>
> The obvious alternative — a `.gitignore` in the worktree — only fixes half, and that half is the one
> that mattered least:
>
> | | `.gitignore` | `exclude` |
> |---|---|---|
> | new files added by provisioning | hidden | hidden |
> | tracked files deleted by provisioning | **still in the diff** | hidden |
> | costs you a change to a tracked `.gitignore` | yes | no |
>
> An ignore rule only governs files git does not already track. Delete something git tracks and the
> deletion stays in the diff however it is ignored. `exclude` filters the diff itself, so it covers
> deletions, additions, and modifications alike.
>
> ### What `exclude` cannot do
>
> It filters the diff. It does not change the worktree.
>
> A reviewer that goes looking for evidence still finds empty submodule directories, because git does
> not check submodules out into a linked worktree. Nothing is missing — that is simply what a
> worktree looks like — but reviewers have burned whole passes reporting it, and no exclude entry
> would have stopped them, because the finding never came from the diff.
>
> That one is handled in `mdbook-review-contract.md` instead, which names empty submodules, the provisioning,
> a copied-in runbook binary and the absence of build output in the tree as normal and never findings,
> with `NOT_VERIFIED` as the escape valve when one genuinely blocks a check.
>
> Worth keeping straight when something new starts showing up in reports: **if it is in the diff, use
> `exclude`; if it is something a reviewer found by looking around, the contract is the only place that
> can reach it.**
>
> ### It refuses rather than producing nothing
>
> A worktree identical to its baseline stops with "nothing to review", instead of starting eight
> reviewers on an empty diff and returning eight reports that say nothing.

---

> ## `aggregate`
>
> Reads the `[aggregate]` table of `config.toml`, with the same `[global]` fallback, config lookup and
> flag-beats-config rule as the others.
>
> ```toml
> [aggregate]
>
> prompt = "./prompts/aggregate-prompt.txt"     # opening prompt
> label_suffix = "aggregate"            # -> "<label_stub> aggregate"
>
> # target_plan = "MT-1.md"             # what was being implemented; usually [global]
> # directory   = "/tmp/..."            # defaults to [worktree].destination
> # reports     = ".review"             # where review wrote; usually [global]
> # label       = "MT-1 aggregate"      # names the workspace outright
> # convergence_passes = 3              # consecutive clean passes that count as done
> # dangerously_approve = true          # usually [global]
> ```
>
> | Flag | Setting |
> |---|---|
> | `--close` | close the aggregator's workspace instead of starting one |
> | `-p, --prompt` | `prompt` |
> | `-t, --target-plan` | `target_plan` |
> | `-d, --directory` | `directory` |
> | `-o, --reports` | `reports` |
> | `-P, --pass` | aggregate a named pass instead of the most recent |
> | `--allow-unfinished` | consolidate a pass with a lens still missing |
> | `-n, --convergence-passes` | `convergence_passes` |
> | `-l, --label` | `label` |
> | `-x, --program` | `program` |
> | `-a, --arg` | `args`, repeatable |
> | `--dangerously-approve` | `dangerously_approve = true` |
> | `--no-dangerously-approve` | `dangerously_approve = false` |
>
> ### What a run does
>
> 1. Finds the passes under the reports root and picks the most recent, or the one `-P` names.
> 2. Refuses if any lens has not written its report.
> 3. Starts one session that reads the reports and writes `<pass>/aggregate.md`.
>
> The consolidated document lands beside the reports it came from, so a pass directory holds the whole
> story: the diff that was reviewed, what each lens said, and the single list that came out of it.
>
> ### It refuses an unfinished pass
>
> A pass with a lens still running would be consolidated as though that lens had nothing to say, and
> the result would look complete. So a missing report stops the run.
>
> **An empty report counts as missing.** A reviewer that dies mid-write leaves a file with nothing in
> it, and a length check is what tells that apart from a lens that finished.
>
> `--allow-unfinished` overrides it and names which lens is absent, for when a reviewer has genuinely
> failed and you want the others consolidated anyway.
>
> ### History is only what came before
>
> The aggregator is given the earlier passes, and nothing later. `-P 1` gets no history at all even
> when 002 and 003 exist.
>
> A later pass reviewed a different tree. Showing it would be handing the aggregator the future, and a
> finding "already resolved in 003" means nothing when judging what pass 1 said about the code as it
> was then.
>
> Earlier passes are given as **directories**, not as a list of every report file. The aggregator opens
> the ones a finding makes it want to check, rather than starting with a screen of paths.
>
> ### What the aggregator may not do
>
> This is the role your review contract warns about most, because its mistakes are invisible. Four
> prohibitions carry the weight:
>
> **It may not verify findings.** Not against the source, not against the diff. A reviewer cited
> evidence; the implementer answers it. An aggregator that checks first and drops what it disbelieves
> ends the run with no recorded disputes — which reads as agreement when it was one role deciding
> alone. The single exception is arbitrating a contradiction; see below.
>
> **It may not write replacement wording or prescribe a fix.** Where a finding admits several remedies
> it says so and lets the implementer choose and justify.
>
> **It may not add findings of its own.** Something every reviewer missed is a gap in the review, not
> a line item here. It tells you, and the gap gets handled as what it is.
>
> **It may not drop a finding because the other lenses did not mention it.** They were not looking
> for it. Silence from a lens is not a vote, and counting it as one loses exactly the finding that
> mattered.
>
> ### The document is a work order, not a record
>
> `aggregate.md` is read by one agent, `address`, and every line in it is something that agent fixes.
> So the aggregator **writes each issue itself, in its own words**, numbered from 1 within its block:
>
> ```text
> MATERIAL:
> 1. backend/tenant/src/client.rs:44 — the doc comment says the prefix never changes
>    for the life of the process; `mark_verified` rewrites it.
>    breaks: an operator correcting a placement key, whose dashboard keeps showing
>            the old address until the service is restarted.
> ```
>
> Five lines per issue, and no commentary anywhere in the file.
>
> Which lens raised it, how many did, what each of them said, the losing side of a contradiction, the
> history of the finding across passes — none of it reaches the document. `address` cannot act on any
> of it, and each line of it is a line read for nothing.
>
> This was not mature-plan's original shape. Its aggregator used to carry findings verbatim with their
> lens and source, merge notes explaining each merge, per-finding history, and sections for recurring
> items, dropped items and convergence. On a real thirteen-pass run that produced a **684-line document for
> four issues**, built out of 252 lines of reviewer input. About 85% of it was bookkeeping.
>
> The bookkeeping is still done — it just goes to you, in the session, rather than into the file the
> implementer opens. Same work, different reader.
>
> ### Convergence
>
> The aggregator is the only role that sees the sequence of passes, so it is the one that says whether
> the implementation has settled.
>
> ```toml
> convergence_passes = 3
> ```
>
> Three passes in a row is this repository's figure. Each clean pass is all eight lenses finding
> nothing on the same tree. `-n` overrides it. Lowering it to 1 buys speed by accepting a single clean
> pass as the whole answer.
>
> A pass is clean when its document ended with nothing blocking and nothing material. **The count
> resets to zero on any pass that was not clean, and on any change to the tree** — a clean pass on a
> tree that has since moved says nothing about the tree you have now. That second half is the rule an
> agent would most easily forget, so it is stated outright.
>
> It reports the working, not just the verdict — **to you, in the session.** It is not written into
> `aggregate.md`, because the implementer does not act on it:
>
> ```text
> pass 003: UNRESOLVED_COUNT 0, fingerprint c169a7d1
> pass 002: UNRESOLVED_COUNT 0, fingerprint 4f0b19ae
> pass 001: no convergence reported
> consecutive clean: 2 of 3
> converged: no
> ```
>
> It shows the working because it is grading its own work. It decided the earlier passes were clean, so
> a bare `converged: yes` is one role's third opinion about its own two earlier opinions. Both numbers
> it cites are already on disk — `UNRESOLVED_COUNT` in each `aggregate.md`, the fingerprint in each
> `diff.patch` header — so anyone, or a binary written later, can check the claim without asking it.
>
> **A pass with no readable `UNRESOLVED_COUNT`, or a `diff.patch` with no fingerprint, counts as
> zero**, and the streak restarts at the first pass that has both. Those documents predate the rules
> that decide what clean means now, so a `0` in one of them was a weaker claim than a `0` is today.
> Inheriting a streak from them would quietly count the old evidence as equal.
>
> ### Contradictions are arbitrated
>
> Where two lenses want opposite things, the aggregator settles it. It is the only role that sees both
> positions, so leaving it open moves the problem to someone with less to go on.
>
> It uses the authority order from the review contract, and says which level decided:
>
> 1. an explicit user directive, including what the plan and its augmentation settle. They hold the
>    decisions the mdbook skills defer to the user;
> 2. a binding repository instruction — `AGENTS.md`, `CLAUDE.md`, the mdbook skills and
>    `conventions.md`, a stated convention;
> 3. verified behaviour and source evidence;
> 4. reviewer preference.
>
> Level 3 is why verifying is allowed here and nowhere else. A contradiction is often a question of
> fact — does the book build, does this option exist in the code — and one lens is simply wrong. To
> settle it, the aggregator may run the two checks and read; nothing else. The contract makes
> the same carve-out: the orchestrator must not verify in the implementer's place *"except when
> arbitrating a dispute"*.
>
> **Only the result reaches the document.** The losing position is not carried, and neither is the
> argument. If what stands leaves something to fix, it appears as an ordinary numbered issue; if it
> does not, nothing appears.
>
> Both positions, the decision, the evidence and **the authority level** are reported to you instead —
> and that last one is what tells you how much to trust it. A contradiction settled by a quoted rule is
> a different thing from one settled on reviewer preference, and the skill says which.
>
> The same rule covers a finding a previous pass already answered. The aggregator reads every earlier
> `response.md`, so it knows what was accepted and fixed and what was disputed on evidence. A lens
> re-raising a settled dispute is not making a new finding: **the aggregator decides whether the
> dispute still holds.** If it does, the issue never reaches the document. If this pass's evidence
> overturns it, the issue goes in plainly, with no account of what came before. Either way the
> implementer is never sent to re-argue a case, and never handed the history to weigh itself. That is
> the whole of the anti-flip-flopping mechanism, and it lives in the one role that sees every pass.
>
> What the order cannot settle goes to `NEEDS_DECISION` — two binding instructions genuinely in
> conflict, or a choice turning on intent nobody wrote down. That stops the loop until you answer it,
> so it should almost always be empty. Deciding is what the role is for, and reviewer preference is a
> level of the order rather than a reason to escalate: a contradiction with no rule and no fact behind
> either side is still the aggregator's to call.
>
> ### When the plan is silent
>
> The mdbook skills say to ask the user when the code does not settle a result. Once the loop has
> started, nobody asks: `address` runs unattended. Your chance to step in is the aggregate session.
>
> 1. A reviewer flags a result that nothing supports: not the code, the project's docs, the plan or the
>    augmentation.
> 2. The aggregator puts it under `NEEDS_DECISION`, and you answer it in the session.
> 3. The aggregator moves it into `MATERIAL` as an ordinary numbered issue: the plan is silent on this
>    point, this is what is correct, and the page must match. It updates `UNRESOLVED_COUNT`. Because it
>    is your answer, stating the correct value does not break its rule against prescribing fixes. It
>    edits no page and no augmentation.
> 4. `address` accepts the issue, fixes the page, and records your answer as an augmentation entry.
> 5. Next pass, reviewers trace the result to that entry and stop flagging it.

---

> ## `address`
>
> Reads the `[address]` table of `config.toml`, with the same `[global]` fallback, config lookup and
> flag-beats-config rule as the others.
>
> ```toml
> [address]
>
> prompt = "./prompts/address-prompt.txt"       # opening prompt
> label_suffix = "address"              # -> "<label_stub> address"
>
> # target_plan = "MT-1.md"             # what was being implemented; usually [global]
> # reference_docs = ["AGENTS.md"]      # conventions corrections must follow; usually [global]
> # directory   = "/tmp/..."            # defaults to [worktree].destination
> # reports     = ".review"             # where review wrote; usually [global]
> # label       = "MT-1 address"        # names the workspace outright
> # dangerously_approve = true          # usually [global]
> ```
>
> | Flag | Setting |
> |---|---|
> | `--close` | close the session's workspace instead of starting one |
> | `-p, --prompt` | `prompt` |
> | `-t, --target-plan` | `target_plan` |
> | `-r, --reference-doc` | `reference_docs`, repeatable |
> | `-d, --directory` | `directory` |
> | `-o, --reports` | `reports` |
> | `-P, --pass` | answer a named pass instead of the most recent |
> | `--force` | start even when there is nothing outstanding |
> | `-l, --label` | `label` |
> | `-x, --program` | `program` |
> | `-a, --arg` | `args`, repeatable |
> | `--dangerously-approve` | `dangerously_approve = true` |
> | `--no-dangerously-approve` | `dangerously_approve = false` |
>
> ### Why this is not just `implement` again
>
> `implement` builds from a plan. `address` works from a list of claims about work that already exists,
> and it owes an evidence-backed answer to each one **before** changing anything. That rule is the
> load-bearing part of the review contract:
>
> > Agent 02 may accept a finding or respond with exact repository evidence... Do not apply a
> > correction until you have answered.
>
> Pointed at an `aggregate.md`, `mdbook-implement-plan` would read the findings as a to-do list and start
> editing. Nothing in it asks for an answer, which is how a run ends with no recorded disputes — and
> that reads as agreement when nobody was actually asked.
>
> ### What a run does
>
> 1. Finds the latest pass, or the one `-P` names.
> 2. Refuses if it has no `aggregate.md` — findings are answered from the consolidated list, not from
>    each lens's separate report.
> 3. Refuses if that document says `UNRESOLVED_COUNT: 0`.
> 4. Starts one session that writes `<pass>/response.md`.
>
> ### The refusals
>
> **No aggregate yet** says so and names the tool to run. The consolidated list is the thing a response
> can be matched back against; eight reports have no single shape to answer.
>
> **Nothing outstanding** stops the run. A clean pass is what the loop is aiming for, and starting a
> session on it invites changes nobody asked for on a tree that was about to be promoted. `--force`
> overrides.
>
> ### The aggregate is the only input
>
> The session is handed the consolidated document and nothing else — not the reports it was built
> from.
>
> That was not mature-plan's first design. Passing the reports alongside looked helpful, on the reasoning that
> disputing a finding might need the reviewer's fuller wording. It is not: those reports still contain
> the duplicates the aggregator merged and the losing side of every contradiction it settled. An agent
> reading them answers some findings twice and re-opens arguments already decided on evidence it never
> saw.
>
> So the reports are left out of the prompt, and the agent is told not to go looking. A finding it
> cannot understand from the document goes under `BLOCKED` instead.
>
> **An unreadable count starts anyway**, reporting `UNRESOLVED_COUNT: unreadable`. That asymmetry is on
> purpose: the cost of an unnecessary run is small, and the cost of silently skipping real findings is
> not.
>
> ### What the agent must do
>
> **Read the reference docs and the mdbook skills in full, before the first correction.** These are
> the conventions the work was judged against, and what the corrections get judged against next pass.
>
> They matter more here than during implementation, because a finding usually names a rule without
> quoting the part you need. "Each step opens with a `[!WHY]`" does not say what comes after it — the
> skill does. Correcting from the finding alone produces a fix that satisfies the sentence and breaks
> the rule, and that is a finding next time round.
>
> The response lists every doc it was given, marked read or unread, so the claim stays checkable.
>
> **Answer before correcting.** Every finding gets accepted, or disputed with an exact path, symbol,
> and line. An answer written after the fix is a justification for what was already done, and it always
> agrees with itself.
>
> **Disputing needs evidence too.** "I disagree" without a citation is a refusal, and is read as one.
>
> **Fix only what was accepted.** Anything noticed along the way goes under `NOTICED` with the code
> left alone — the tree is about to be reviewed again, and unrequested changes are how a clean pass
> turns dirty.
>
> **Keep the neighbours in step.** A correction that changes a page's position, title or name also
> changes `SUMMARY.md`, the summaries and both neighbouring `[!NEXT]` cards.
>
> **Never ask you anything.** An issue it cannot settle goes under `BLOCKED`. One that says the plan is
> silent on a point is fixed, and recorded as an augmentation entry.
>
> **Re-validate.** The two checks after each correction, and again before returning.
>
> **Cite issues by their number.** The document numbers them within each block, so a response answers
> `BLOCKING 1` and `MATERIAL 3` rather than restating the issue and hoping the two line up.
>
> ### A zero-dispute run is a warning sign
>
> Both the agent and the skill say so outright. Eight reviewers working from a diff, unable to run
> what the pages describe, will get some things wrong. A response accepting every finding usually means none of them
> were checked against the source, and the skill is told to report the dispute count rather than only
> the acceptance count.

---

> ## `write`
>
> Reads the `[write]` table of `config.toml`, with the same `[global]` fallback, config lookup and
> flag-beats-config rule as the others.
>
> ```toml
> [write]
>
> prompt = "./prompts/write-prompt.txt"         # opening prompt
> label_suffix = "write"                # -> "<label_stub> write"
>
> # target_plan = "MT-1.md"             # names the output too; usually [global]
> # directory   = "/tmp/..."            # defaults to [worktree].destination
> # source      = "D:/git/example-project"  # defaults to the worktree's own repo
> # reports     = ".review"             # where review wrote; usually [global]
> # label       = "MT-1 write"          # names the workspace outright
> # dangerously_approve = true          # usually [global]
> ```
>
> | Flag | Setting |
> |---|---|
> | `--close` | close the session's workspace instead of starting one |
> | `-p, --prompt` | `prompt` |
> | `-t, --target-plan` | `target_plan` |
> | `-d, --directory` | `directory` |
> | `-S, --source` | `source` |
> | `-o, --reports` | `reports` |
> | `-P, --pass` | write from a named pass instead of the most recent |
> | `-l, --label` | `label` |
> | `-x, --program` | `program` |
> | `-a, --arg` | `args`, repeatable |
> | `--dangerously-approve` | `dangerously_approve = true` |
> | `--no-dangerously-approve` | `dangerously_approve = false` |
>
> ### What a run does
>
> 1. Finds the pass to write from — the most recent, or the one `-P` names.
> 2. Refuses unless that pass has a `diff.patch`. Without it there is nothing to write from.
> 3. Works out where the plan goes, from `target_plan` and the source repository.
> 4. Starts one session that reads the diff and writes that single file.
>
> ```
> config settings/claude/config.toml
> settled tree D:/temp/worktrees/2026-12-01-example-project-MT-1
> diff D:/temp/worktrees/2026-12-01-example-project-MT-1/.review/003/diff.patch
> writing D:/git/example-project/docs/plans/MT-1-mature.md
> ```
>
> ### The output is named after the plan
>
> `-mature` goes before the extension, and the input plan's own directories are kept. So
> `docs/plans/MT-1.md` becomes `<source>/docs/plans/MT-1-mature.md`, sitting beside the plan it came
> from.
>
> `target_plan` is therefore required here, unlike everywhere else it is optional. Without it there is
> no name to derive and the run refuses.
>
> ### It writes outside the worktree, on purpose
>
> This is the one write outside the worktree in the whole arrangement, and it has to be: the worktree
> is deleted and the plan is the deliverable.
>
> The target repository is **read from git**, not configured — the worktree's common git directory is
> `<repo>/.git`, so its parent is the repository. `[worktree].source` already said it once, and two
> places to state the same thing is one place to get it wrong. `source` and `-S` exist for when you
> want it somewhere else.
>
> ### It sees the diff and nothing else
>
> The reports, the consolidated document and the response are deliberately not offered. They record
> what was wrong on the way here; none of it is in the settled tree.
>
> The writer's job is to present what is settled, and history the executor cannot act on would only
> invite it to explain how the code got this way instead of how to apply it. It reads the settled
> worktree itself whenever an operation needs exact final content.
>
> ### Why a plan and not a patch
>
> A patch applies or it does not. A plan is executed by a person against a repository that has moved
> on since the worktree was cut, one operation at a time, with the reasoning in front of them.
>
> The format that binds it is `.claude/references/mdbook-plan-operation-format.md`: stage order, anchor rules,
> operation templates, and a self-check. Its hard rule is that every `Find` anchor must match **exactly
> once** in its baseline file — counted in the file, not assumed. An anchor matching twice or not at
> all stops the executor dead, and it is the one failure the review loop could not have caught, because
> it is not in the docs.
>
> ### What the format says about pages
>
> The format is mature-plan's, changed where a plan of pages differs from a plan of code:
>
> - **Stage order.** Repository files outside the book, only those the plan named, such as
>   `.gitignore`; book setup (`book.toml`, assets, `theme/highlight.js`, `src/assets/os-shells/` and
>   runbook theme files); `src/SUMMARY.md`; `src/manual-testing/README.md`; the `common/setup/` and
>   `common/teardown/` docs; each feature in `SUMMARY.md` order, its `README.md` and then its groups
>   and tests in run order; any other page in the diff; final verification. No stage claims to build
>   on its own: with `create-missing = false`, `SUMMARY.md` names pages that later stages create.
> - **Copies, not content.** A file byte-identical to one under `.claude/skills/<skill>/assets/`
>   becomes a copy command, and the writer compares the two files to be sure.
>   `runbook/runbook-contexts.js` becomes `runbook generate --book <book>`, which you run. A file that
>   should be a copy but differs goes in as content, and the writer tells you.
> - **Commands for both platforms.** Every command you run comes as a pair: a `bash` block for Linux
>   and macOS, then a `powershell` block for Windows, each under a bold label naming its platforms.
> - **Anchors.** Page lines like `> [!WHY]`, `>`, `### 1.` and closing fences repeat throughout a
>   page, so an anchor is widened until it matches once.
> - **Pages inside fences.** A page's Markdown has fences of its own, some inside blockquotes, so its
>   outer fence is `markdown`, with one more backtick than the deepest fence inside it.
> - **Verification** is `mdbook build <book> -d <temp dir>`, plus `runbook check` in a runbook book,
>   each expected to exit 0.
>
> The writer reads, and runs at most the two checks.

---

> ## The plan augmentation
>
> The plan is written before the work is, and **nothing in the loop may edit it.** It is the record of
> what was asked for, and changing it turns a deviation into an agreement nobody made.
>
> That leaves a gap. Some of what a plan says turns out to be wrong — a premise the tree disproved, a
> line of code quoted in it that the review has since corrected. The tree gets fixed, the plan does
> not, and every subsequent pass sees the same divergence and raises it again. It cannot be fixed and
> it cannot be dismissed, so it recurs until the run is abandoned.
>
> Worse, `write` reads the original plan. A statement corrected in the tree but left standing in the
> plan is copied into the plan written back to the live repository, which reinstates a defect the work
> already paid to fix.
>
> So the plan carries an augmentation: the same filename with an `aug-` prefix, beside it.
>
> ```text
> MT-1.md          the plan, never edited
> aug-MT-1.md      corrections to it
> ```
>
> ```markdown
> # Augmentation — MT-1.md
>
> Corrections to MT-1.md. Where this contradicts the plan, this is correct.
>
> ## MT-1.md:42 — the service feature
> plan says: "`example service disable` stops the service"
> correct:   `example service disable` stops the service from starting at boot and
>            leaves it running.
> ```
>
> It also records what was settled where the plan said nothing. An entry like that names the plan
> section the point belongs to, says the plan says nothing on it, and states the correct fact about
> the software.
>
> ### One writer, everyone reads
>
> **`address` is the only role that writes it**, and only by accepting an issue that says the plan is
> wrong, or that it is silent on a point you have since settled. The entry *is* the fix, and `FILES_CHANGED` names it like any other file. Entries are appended
> and never rewritten.
>
> Everyone else reads it, and for all of them the rule is the same: **where the augmentation
> contradicts the plan, the augmentation is what the plan means.**
>
> - the **reviewers** read it directly after the plan. A divergence it has already corrected is
>   not a finding — raising one asks for the tree to be changed back to something known to be wrong;
> - **`aggregate`** withholds any such finding rather than passing it to the implementer, and reports
>   how many it withheld;
> - **`write`** carries every correction into the plan it writes.
>
> That closes the leak: a plan defect is recorded once, stops recurring, and reaches the deliverable.
>
> ### `write` puts it near the top, not at the back
>
> The corrections become a required section of the mature plan called **`Corrected requirements`**,
> immediately after `Objective` and before `Baseline`, wrapped in a single `[!IMPORTANT]` admonition.
> It is the second thing the executor reads, and it is omitted entirely when there was no
> augmentation.
>
> ````markdown
> ## Corrected requirements
>
> > [!IMPORTANT]
> > Requirements in the objective above that were found to be wrong. Where these
> > contradict it, these are correct.
> >
> > **Disabling the service does not stop it**
> >
> > - believed: `example service disable` stops the service.
> > - correct: `example service disable` stops the service from starting at boot, and leaves it
> >   running.
> ````
>
> Position and callout are both required, and `mdbook-plan-operation-format.md` fails a plan missing either.
>
> The position is the first half. These are corrections to the objective directly above them, and a
> reader who takes the objective at face value and meets the correction ten pages later has already
> reasoned from a false premise.
>
> The callout is the second. A plain section under the objective reads as more of the objective, when
> what it actually does is contradict it. One admonition for the whole section, never one per entry —
> stacked callouts read as boilerplate and stop being noticed, which is the failure they exist to
> prevent.
>
> Both matter because this is the easiest content in the plan to lose. Every other section describes
> the settled tree, and a correctly built tree carries no trace of a premise that was wrong on the way
> — the operations read identically whether the executor knows or not.
>
> ### It never mentions this workflow
>
> No pass numbers, no findings, no lens names, no agents, no reference to the loop at all. Not in an
> augmentation entry, not in the file's preamble, not in the `Corrected requirements` section that
> carries it into the plan. An entry is a plain statement about the plan and the software, and if one
> cannot be written without naming the review that produced it, it is about the review and does not
> belong there. `mdbook-plan-operation-format.md` fails a plan that names one.
>
> Two things depend on that.
>
> **The delivered plan is executed by a person in a repository where none of this machinery exists.**
> "Corrected in pass 013" is a reference they cannot follow. They get the correction stated plainly,
> in a section that stands on its own.
>
> **The reviewers are blind on purpose.** They have not seen earlier findings and must not be told what
> earlier passes concluded. The augmentation is one of the few documents they read that a later stage
> wrote, so an entry mentioning a finding is a back channel into reviews that are only worth anything
> while they are independent. A statement about the plan is safe to hand them. A statement
> about the review is not.

---

> ## Closing a workspace
>
> `implement`, `review`, `aggregate`, `address`, and `write` all take `--close`. It shuts the workspace
> their `label` names, and its panes go with it.
>
> ```
> ./target/release/review --close
> ./target/release/implement --close
> ./target/release/aggregate --close
> ./target/release/address --close
> ./target/release/write --close
> ```
>
> Nothing on disk is touched. Reports stay in `.review/`, the worktree stays where it is.
>
> Three behaviours worth knowing, the same in both:
>
> **Matched by label, not id.** The id was printed once at the start of a run you are no longer looking
> at; the label is in your config.
>
> **Closes every match.** Run `review` three times and three workspaces carry that label. All of them
> go, which is what "close the review windows" means in practice.
>
> **Runs before the directory checks.** A worktree you already deleted is exactly when a leftover
> workspace is still sitting in the sidebar, so refusing to tidy up then would be backwards. Nothing to
> close is reported and exits zero — a no-op, not a failure.
>
> ### They are not the same act
>
> The flag behaves identically; what it costs does not.
>
> A reviewer that has written its report has nothing left to say, so closing it is tidying up. An
> `implement` session may be **mid-edit**, and closing takes the session with it along with anything it
> had not written yet.
>
> Same flag, and worth a glance at the pane before using the second one.

---

> ## The agents and skills
>
> `.claude/` holds the pieces that pair with these tools: a skill per job, an agent per review lens,
> plus a reference the reviewers share.
>
> **Implementing**
>
> - **`skills/mdbook-implement-plan/SKILL.md`** — the `/mdbook-implement-plan` command. Confirms it is in a
>   disposable worktree, then writes the manual testing docs from the plan in that same session and
>   reports evidence that the book builds. Writes only inside the worktree, and never creates commits,
>   branches, or any ref. No agent behind it: a subagent gets a fixed tool list and cannot reach the
>   tooling the session can.
>
> **Reviewing — one agent and one skill per lens**
>
> - **`agents/audit-<lens>.md`** ×8 — each holds exactly one lens, names the mdbook skill sections it
>   presses on, and names the other seven only to say they are not its job. Tools: `Read`, `Write`,
>   `Glob`, `Grep`, `Bash`, and no `Edit`.
> - **`skills/review-<lens>/SKILL.md`** ×8 — the `/review-<lens>` commands. Thin: they hand off.
> - **`references/mdbook-review-contract.md`** — read by every agent. What they must read, what they may and
>   may not run, the scope rule, what a worktree normally looks like, the built book, what counts as
>   material, and the report format.
>
> **Consolidating, answering and writing — skills with no agent behind them**
>
> - **`skills/mdbook-aggregate-review/SKILL.md`** — the `/mdbook-aggregate-review` command.
> - **`skills/mdbook-address-findings/SKILL.md`** — the `/mdbook-address-findings` command.
> - **`skills/mdbook-write-plan/SKILL.md`** — the `/mdbook-write-plan` command.
> - **`references/mdbook-plan-operation-format.md`** — read by `mdbook-write-plan`. Stage order, anchor rules,
>   operation templates, and the self-check the finished plan has to survive.
>
> These have no subagent, and neither does `mdbook-implement-plan`. The session that runs the command does
> the work itself.
>
> That was not mature-plan's first design, and the reason for changing it is worth keeping. A subagent
> leaves the session relaying a document it had no part in producing — it sees `Done (47 tool uses)` and a file,
> then describes checks it never ran. In practice that produced a summary asserting a gate was green
> when one clippy command had been verified, an invented claim that a low dispute rate was "the shape
> of a pass that actually checked", and three changes of position under mild pushback.
>
> The reviewers keep their agents because `audit-*` genuinely holds no `Edit` tool, which is a
> restriction worth the handoff. `address` gained nothing from it: its agent had exactly the tools the
> session already had. `mdbook-write-plan` says it outright — the person reading a plan needs the account to
> come from whoever counted the anchors.
>
> ### The scope rule
>
> The contract says the handed diff file **defines** what is under review, and that a reviewer must
> never build its own.
>
> That matters more than it sounds, because the same contract encourages `git diff` as free evidence —
> it costs nothing and catches claims a bare assertion hides. A reviewer taking that encouragement and
> running `git diff HEAD` sees everything `exclude` removed. So all three mentions now agree: `git
> diff` is for inspecting a file you are already reviewing, never for deciding what is under review.
>
> If the diff looks incomplete, that goes under `NOT_VERIFIED` naming what was expected. It does not
> license going to find it.
>
> ### Use the index, not grep
>
> A page's commands, options and output have to be traced to the code, and "who prints this message"
> or "where is this option defined" are questions `rg` only appears to answer. Where the target has a
> code index, the contract tells reviewers to check what MCP servers they have before falling back to
> text search.
>
> The servers have to be enabled in the worktree first. A project MCP server needs approving before a
> session may use it, and that is what `worktree-settings.json` and `copy_to` are for. It ships with
> none, because the server names come from the target's `.mcp.json`:
>
> ```json
> { "enabledMcpjsonServers": [] }
> ```
>
> List the target's servers there, if it has any.
>
> Text search is still right for literal things — a config value, a string constant, prose in a
> document — and reviewers are asked to say which they used.
>
> One trap comes with it: rebuilding an index writes into the tree. The contract says to prefer the
> querying tools, and that a stale index is a `NOT_VERIFIED` entry rather than something to fix.
>
> ### What a worktree normally looks like
>
> Two things about a prepared worktree are stated as normal and never findings:
>
> - **Submodules are empty.** Git does not check them out into a linked worktree. Also spelled out:
>   code referencing a path inside one is not a broken reference, and an empty submodule is not
>   evidence a dependency was removed. Those are the two shapes the false finding takes.
> - **Provisioning added and removed files**, which is why the diff and the tree disagree. That
>   includes a runbook binary copied in, and no build output anywhere in the tree.
>
> Both have cost real review passes. The framing that should stop it: a finding about the shape of the
> worktree is a finding about the harness, and the harness is not what the reviewer was asked to audit.
>
> ### What counts as material
>
> The bar is a question every blocking and material finding must answer in the finding itself: **what
> breaks, for whom, and when.** The victim is the tester. A finding that cannot fill it in is minor,
> and the reviewer downgrades it rather than passing an opinion along.
>
> One of these has to be true:
>
> - a tester following the page gets a wrong result, a failure they can't act on, or a changed machine
>   they can't put back;
> - it breaks a rule quoted — not paraphrased — from `AGENTS.md`, `CLAUDE.md`, a reference doc, an
>   mdbook skill or `conventions.md`;
> - it fails `mdbook build` or `runbook check`, or breaks a link or the `[!NEXT]` chain in the built
>   book;
> - the diff leaves out something the plan or augmentation asks for, or adds something they don't;
> - it states a command, option, path or output that the code, the project's docs, the plan or the
>   augmentation don't support. `conventions.md` says "Never invent behaviour."
>
> Named as minor outright: "this would be better as X", and "this is inconsistent with that file"
> unless a rule says the two must match.
>
> **Prose on the pages gets the same test.** A statement that is **wrong** is material — it tells the
> tester something the software does not do. One that could be **worded better** is minor.
>
> **Why the bar is this high.** Every accepted finding changes the tree, and a changed tree hands eight
> fresh blind readers new pages to find things in and resets convergence. A pass spent on a preference
> is a pass that manufactured its own successor. Convergence is only reachable if the things raised are
> the things that would actually hurt someone.
>
> It is enforced twice: the reviewer applies it, and the aggregator drops anything arriving without a
> consequence rather than passing it on — telling you how many it dropped and which lens raised them.
>
> ### The built book
>
> Reviewers build the book into their temp directory and read the HTML as files, never in a browser.
> Each skill's script is a fixed transform on simple selectors, so what it will draw can be inferred
> from the HTML:
>
> - `steps.js` makes a card of each `main > blockquote` whose first line is `[!PURPOSE]`, `[!SETUP]`,
>   `[!TEARDOWN]` or `[!NEXT]`, and of each step heading matching `/^[A-Z]?\d+\./`;
> - `callouts.js` and `expected.js` act on `main blockquote` by its first line;
> - `os-shells.js`, `expected.js` and `source.js` act on `pre > code` by its classes.
>
> Reviewers read the selectors in the book's own copy of each script and check the HTML against them.
> What cannot be inferred goes under `NOT_VERIFIED` for you to check by eye: how the result looks on
> screen, whether a script throws in the browser, the OS icons (fetched over HTTP), and the Setup and
> Teardown dialogs.
>
> ### Per-lens counts
>
> The aggregator reports what each lens raised, before any merging:
>
> ```text
> plan-fidelity: 0 blocking, 1 material, 2 minor
> repo-directives: 0 blocking, 0 material, 1 minor
> truth-against-the-code: 1 blocking, 3 material, 4 minor
> layout-summary-and-links: 0 blocking, 2 material, 0 minor
> page-and-step-structure: 0 blocking, 1 material, 3 minor
> commands-platforms-and-elevation: 0 blocking, 2 material, 1 minor
> machine-safety: 0 blocking, 0 material, 0 minor
> book-wiring-and-rendering: 0 blocking, 0 material, 2 minor
> ```
>
> To you, not into the document — `address` has no use for them. They will not sum to
> `UNRESOLVED_COUNT` once duplicates are merged and consequence-less findings are dropped, and the
> aggregator says so rather than reconciling them.
>
> They exist because a lens reporting nothing is ambiguous. A lens that finds nothing because the change
> never touched its territory looks exactly like a lens that did not look properly — until you can watch
> it happen every pass while the others find plenty. Merged into one list, that is invisible. With
> eight lenses, a lens reporting nothing pass after pass is more likely to mean the change never reached
> its territory, such as `machine-safety` on a run with no setup docs. It is still worth showing.
>
> ### When a role may involve you
>
> Almost never. Every role that talks to you carries the same bar.
>
> A question answerable by reading a file or running a command is not a question. And **"I could do X,
> want me to?" is not a question either** — either X is in scope, in which case do it, or it is not, in
> which case record it where the next stage reads it.
>
> Escalation is three cases: two binding instructions genuinely conflict with nothing ranking them; the
> answer turns on intent written down nowhere; or acting would reach outside the worktree or be
> irreversible. When it does escalate, it does so once, with both roads and what each costs.
>
> Before the loop, the plan is your voice: `implement` stops and lists its open questions rather than
> guessing. Once the loop has started, `address` never asks you anything, and the aggregate session is
> where you step in.
>
> This came from watching mature-plan's `address` ask permission to even up an inconsistency it had just found — a
> decision it was better placed to make than the person being asked.
>
> ### Why one agent per lens
>
> A single reviewer agent describing all eight lenses puts seven irrelevant lens descriptions in every
> reviewer's context. The reviewer tracing commands to the code should not have the book-wiring lens
> sitting next to it — that is a standing invitation to drift into someone else's job and do a
> shallower version of both.
>
> Splitting them means each session sees only its own lens. What must **not** differ between lenses —
> what may be run, the material bar, the report format — lives in `mdbook-review-contract.md` instead of being
> copied eight times, so it cannot drift either.
>
> ### Why the skills exist at all
>
> They are thin, and the thin part is the point. The audit has to happen **inside** the agent.
>
> The agent may write exactly one file, its report, and holds no `Edit` tool at all. The session that
> receives the prompt holds both. An audit done in the session can quietly change the tree it is
> auditing — a formatter run to "check" something rewrites a page, and the other lenses are then
> reading a different tree than the one they were handed. That restraint is enforced by the tools the
> agent holds rather than by it remembering, so the work has to get there.
>
> A slash command that hands off is much harder to skip than a sentence asking nicely.
>
> ### Reference docs are required reading
>
> The `reference_docs` setting puts a `Reference Docs:` line in the prompt, and both pieces treat that
> line as an instruction rather than background:
>
> - the skill passes every named doc through to the agent, as paths, exactly as given;
> - the agent reads each one **in full before anything else**, and stops if one cannot be read;
> - the agent's report lists every doc it was given, each marked read or unread;
> - the skill checks that list against what it passed, and says so when one is missing.
>
> The point of the last two is that silence cannot pass for compliance. An unread doc has to be
> declared unread, so "I read the conventions" is checkable instead of assumed.
>
> ### Getting them into a worktree
>
> For these to exist inside a prepared worktree, `[worktree]` has to copy them in. They belong in
> `copy_from_after_delete`, which runs after the deletes, so a `delete` entry will not remove them
> again.
>
> The deletes cannot take the whole of `.claude`, as mature-plan's do: the target's mdbook skills live
> in `.claude/skills/`, and every role reads them from there. So only the parts that would run their
> own agents, commands or hooks in the sessions go, with personal settings:
>
> ```toml
> delete = [
>     ".claude/agents",
>     ".claude/commands",
>     ".claude/hooks",
>     ".claude/settings.local.json",
> ]
>
> copy_from_after_delete = [
>     "../../.claude/references/mdbook-review-contract.md",
>     "../../.claude/references/mdbook-plan-operation-format.md",
>     "../../.claude/agents/audit-plan-fidelity.md",
>     # ... one agent per lens ...
>     "../../.claude/agents/audit-book-wiring-and-rendering.md",
>     "../../.claude/skills/review-plan-fidelity/SKILL.md",
>     # ... one review skill per lens ...
>     "../../.claude/skills/review-book-wiring-and-rendering/SKILL.md",
>     "../../.claude/skills/mdbook-implement-plan/SKILL.md",
>     "../../.claude/skills/mdbook-aggregate-review/SKILL.md",
>     "../../.claude/skills/mdbook-address-findings/SKILL.md",
>     "../../.claude/skills/mdbook-write-plan/SKILL.md",
> ]
>
> copy_to = [
>     { from = "./worktree-settings.json", to = ".claude/settings.json" },
>     # a target that gitignores .claude/; brings the runbook binary too
>     { from = "D:/git/example-project/.claude/skills", to = ".claude/skills" },
>     # otherwise, runbook books only; no ".exe" on Linux and macOS
>     #{ from = "D:/git/example-project/.claude/skills/mdbook-runbooks/bin/runbook.exe", to = ".claude/skills/mdbook-runbooks/bin/runbook.exe" },
> ]
> ```
>
> `settings/claude/config.toml` has the full list. `settings.json` comes through `copy_to` rather than
> the list above, because the version the worktree needs cannot exist in this repo. So do the
> target's skills when it gitignores them, and the runbook binary, which the target always
> gitignores. See `copy_to` in the `worktree` section.
>
> Miss `mdbook-review-contract.md` and the reviewers start with no rules and no report format. It is
> the one entry whose absence is silent. `cargo test` checks that the config names it, along with every
> lens's agent and review skill, and that each file it names exists.
>
> A worktree keeps the copies it was made with. After editing any of them, rebuild the tree to pick the
> change up:
>
> ```
> ./target/release/worktree --remove
> ./target/release/worktree
> ```

> ## Layout
>
> ```
> crates/worktree/       the `worktree` binary
> crates/implement/      the `implement` binary
> crates/review/         the `review` binary
> crates/aggregate/      the `aggregate` binary
> crates/address/        the `address` binary
> crates/write/          the `write` binary
> crates/herdr/          library: talking to the herdr server
> crates/common/         library: the bits the binaries share
>
> settings/claude/       the run's configuration: config.toml, worktree-settings.json, prompts/
> mdbook-runtime.toml    says which config is in effect
> .claude/               shared material copied into the worktree: agents, skills, references
> submodules/            mature-plan and mdbook-llm-tools, for reference only
> ```
>
> ### The two libraries
>
> **`herdr`** wraps the `herdr` command: open a workspace, start an agent in a pane or in a split off
> it, in the direction and ratio the caller names, pick a free agent name, close a workspace. It shells out and reads the JSON that comes back, which is the whole reason
> this arrangement is possible — the socket API is scriptable, so nothing here has to drive a terminal.
> It has its own error type, and each binary carries one pass-through variant for it.
>
> **`common`** holds what the binaries all needed anyway: the shape of `[global]` and of the one
> `[worktree]` field the others read, the config lookup order, the list of audit lenses and the pass
> directories they write into, composing a workspace name from a stub and a suffix, dropping a prompt line whose placeholder has nothing to fill it, printing an error's
> whole cause chain, and running a configured list of shell commands.
>
> Most of it either cannot fail or answers with an `Option`, so it stays out of the binaries' error
> enums. `common::run` is the exception: it can fail, so it carries `common::run::Error`, and the binaries that
> use it hold a pass-through variant for it, the same arrangement `herdr` uses.
