# Guided plan operation format

The plan you write is executed by a human, one step at a time, through the `guided-implement` skill.
That skill reads a step, presents it, and stops. It never edits anything. Every rule here exists
because of that: the person applying the plan has only what you wrote.

The plan describes a settled tree. The work is finished and reviewed; you are presenting it, not
deciding it.

## Required sections

1. Objective, and the requirements that governed the work.
2. Corrected requirements — **only when the source plan carried an augmentation**, and omitted
   entirely when it did not.
3. Baseline: the commit the tree was built from, and the diff you wrote from.
4. Complete changed-files inventory.
5. Implementation stages.
6. Final verification.

### Corrected requirements

Second, directly under the objective, because these are requirements from section 1 that turned out to
be wrong. A reader who takes section 1 at face value and meets the correction ten pages later has
already reasoned from a false premise.

They are also the easiest content in the plan to lose. Every other section describes the settled tree,
and a corrected premise leaves no trace in a tree that was built correctly — the operations look
exactly the same whether the reader knows or not.

**The whole section goes inside one `[!IMPORTANT]` admonition.** One entry per correction, carrying
what was believed and what is correct:

```markdown
## Corrected requirements

> [!IMPORTANT]
> Requirements in the objective above that were found to be wrong. Where these
> contradict it, these are correct.
>
> **The object-storage prefix is not fixed for a Tenant's lifetime**
>
> - believed: Platform owns the prefix and it does not change for the life of the Tenant.
> - correct: `AllocationStore::mark_verified` rewrites `key_prefix` when a stub allocation
>   lands, so the prefix can change and a cached copy can go stale.
```

The admonition is required, not decorative. Position alone is not enough — a plain section under the
objective still reads as more of the objective, and this content contradicts what the reader has just
been told. The rendered callout is what makes it survive being skimmed.

One admonition for the section, not one per entry. Several stacked callouts read as boilerplate and
stop being noticed, which is the failure they exist to prevent.

Every correction goes inside it and nothing else does. Do not compress several into one paragraph, and
do not omit one because the operations already reflect it — they always will, and that is not the same
as the reader knowing it.

## Stage order

Fixed. Do not derive it and do not vary it:

1. Repository files outside the book, only those the plan named, such as `.gitignore`.
2. Book setup: `book.toml`, assets, `theme/highlight.js`, `src/assets/os-shells/` and runbook theme
   files.
3. `src/SUMMARY.md`.
4. `src/manual-testing/README.md`.
5. `common/setup/` and `common/teardown/` docs.
6. Each feature in `SUMMARY.md` order: its `README.md`, then its groups and tests in run order.
7. Any other book page in the diff.
8. Final verification.

**No stage claims to build on its own.** Stopping between stages leaves a book that does not build, and
that is expected: with `create-missing = false`, `SUMMARY.md` names pages that later stages create, so
the book cannot build until the last stage. Do not write verification steps that assume otherwise.
Verification belongs where it can actually pass, which is the final stage.

## Anchors

Every `Find` is taken from the **baseline** file — the state before any operation runs. Diff hunks
against one baseline do not overlap, so anchors taken this way all match regardless of the order the
operations are applied in. That is what lets the stages above be an order of presentation rather than
a dependency graph.

**Every `Find` must match exactly once in its file.** Check it. Count the occurrences in the baseline
file before you write the operation. If it appears more than once:

1. Widen the anchor — carry more of the surrounding lines until it is unique.
2. If it still is not unique, lift the anchor to the enclosing block: the whole `fn`, `impl`, `mod`,
   or equivalent that contains it.
3. If that still is not unique, give a line-number landmark with `**Located At:**`.

Never emit an anchor you have not counted. A `Find` that matches twice, or none, stops the person
following the plan at that operation with nothing to go on.

**Page lines repeat.** `> [!WHY]`, a bare `>`, `### 1.`, a closing fence, `> [!NEXT]` — each of these
appears many times on one page, and often identically on every page in a feature. An anchor built from
them almost never matches once. Widen it before you count: carry the step heading or a line of the
step's own text along with it.

## Generated and copied files

Some files in the diff are produced by tools or copied from elsewhere, not typed by people.

**Generated.** `runbook/runbook-contexts.js` is generated from `runbook/runbook-contexts.json`. Never
write its content into the plan. Emit the command that regenerates it, `runbook generate --book <book>`,
which the person runs, placed after the change that makes it necessary. Content pasted from a
generated file is stale the moment anything else moves, and asking a human to type it is asking them
to hand-maintain a tool's output.

**Copied.** A file in the diff that is byte-identical to a file under `.claude/skills/<skill>/assets/`
is a copy, and becomes a copy command, never content. Check the match by comparing the two files, not
by eye. A file that should be such a copy but differs goes in as content, and you report it to the
user.

## Rendering rules

The plan is read in a Markdown renderer. Correct content in unreadable formatting is a failed
deliverable.

- **Never wrap an operation in an outer fence.** An operation is Markdown: a heading, bold labels,
  fenced blocks. Wrapping the whole thing in an outer four-backtick `text` fence collapses every
  payload into one unhighlighted wall and destroys the document outline. It is the single most
  damaging mistake available here.
- **Every fenced block carries a language tag** — `rust`, `bash`, `powershell`, `toml`, `sql`,
  `markdown`, `yaml`, `json`, `text`, `csharp`, `proto`, `css`, `javascript`. Never leave the info
  string empty.
- **Each operation gets its own heading**, one level below its stage. Under `### Stage 3` operations
  are `####`.
- **Heading form:** `#### Stage <N> · Op <M> — <Verb> \`<path>\``, where `<Verb>` is `Create`, `Edit`,
  `Insert into`, `Rewrite`, `Delete`, or `Rename`. For a command or verification:
  `#### Stage <N> · Op <M> — Run in \`<working directory>\``. Number operations sequentially through
  the whole document.
- **Labels are bold.** `**Intent:** <text>` for prose; `**Find**` on its own line above its block.
- **Nested fences:** when a payload is itself Markdown containing fenced blocks, open its fence with
  one more backtick than the deepest fence inside it.
- **Pages are Markdown with fences inside.** A page's payload holds its own command, result and source
  blocks, some of them inside blockquotes. Its outer fence is `markdown`, with one more backtick than
  the deepest fence in the payload: a page whose deepest fence is three backticks goes in a
  four-backtick `markdown` fence, and one that shows a four-backtick fence goes in five.
- **Commands come as a pair.** Every `Run Manually` block in a command or verification operation comes
  twice: a `bash` block for Linux and macOS, then a `powershell` block for Windows, each under a bold
  label naming its platforms. Both blocks must do the same thing.

The four-backtick fences in this reference display the templates as literal text. They are part of
this document, not of the operation.

## Find and replace

````markdown
#### Stage <N> · Op <M> — Edit `<path>`

**Intent:** <what this achieves>

**Find**

```<language>
<exact baseline content, unique in the file>
```

**Replace With**

```<language>
<exact replacement>
```

**Why:** <reason>
````

When the anchor needed a line-number landmark, add it above `**Find**`:

```markdown
**Located At:** `<path>:<line>`
```

## Bounded insertion

````markdown
#### Stage <N> · Op <M> — Insert into `<path>`

**Intent:** <what this achieves>

**Insert After**

```<language>
<exact preceding baseline content>
```

**Insert This**

```<language>
<complete new content>
```

**Insert Before**

```<language>
<exact following baseline content>
```

**Why:** <reason>
````

## New file

````markdown
#### Stage <N> · Op <M> — Create `<path>`

**Intent:** <what this achieves>

**Create File With**

```<language>
<complete file contents>
```

**Why:** <reason>
````

## Complete replacement

Last resort. Permitted only for an existing text file whose changed extent is strictly greater than
`0.50`; exactly `0.50` is not eligible.

```text
changed_extent = max(added_lines, deleted_lines) / max(baseline_line_count, final_line_count)
```

Use the additions and deletions from the diff for that path. If the denominator is zero or the counts
cannot be established, do not use complete replacement. New files use `Create File With` and are never
replacement candidates.

Passing the threshold establishes eligibility, not preference. Also say why bounded edits would be
less clear or less safe for this particular file.

````markdown
#### Stage <N> · Op <M> — Rewrite `<path>`

**Intent:** <what this achieves>

**Replacement Threshold Evidence**

- Baseline line count: <integer>
- Final line count: <integer>
- Added lines: <integer>
- Deleted lines: <integer>
- Changed extent: <decimal and percentage>

**Replace Entire File With**

```<language>
<complete final file contents>
```

**Why:** <reason, including why bounded edits are worse here>
````

## Command

````markdown
#### Stage <N> · Op <M> — Run in `<exact working directory>`

**Intent:** <what this achieves>

**Run Manually**

**Linux and macOS**

```bash
<exact command>
```

**Windows**

```powershell
<exact command, doing the same thing>
```

**Why:** <reason>
````

Use commands for genuinely generated artifacts, copied files and repository-required CLI operations.
Never as a substitute for an edit a person should make by hand.

## Verification

The final stage builds the book, and in a runbook book also runs `runbook check`. The build goes to a
new directory under the system temp directory, never into the repository, and the built book is never
opened: its print page, if a book still has one, starts printing to a real printer as soon as it opens.

````markdown
#### Stage <N> · Op <M> — Run in `<exact working directory>`

**Intent:** <the behaviour or state being proven>

**Run Manually**

**Linux and macOS**

```bash
mdbook build <book> -d "$(mktemp -d)"
```

**Windows**

```powershell
mdbook build <book> -d (New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid()))).FullName
```

**Expected:** each command exits 0.

**Why:** <reason>
````

In a runbook book, a second verification operation runs
`.claude/skills/mdbook-runbooks/bin/runbook check --book <book>` in the same way, as a `bash` and
`powershell` pair, and its **Expected** is exit 0 too.

## Delete and rename

````markdown
#### Stage <N> · Op <M> — Delete `<path>`

**Intent:** <what this achieves>

**Why:** <why the file is obsolete, and the operation that removed its last consumer>
````

````markdown
#### Stage <N> · Op <M> — Rename `<old path>` to `<new path>`

**Intent:** <what this achieves>

**Run Manually**

**Linux and macOS**

```bash
git mv <old path> <new path>
```

**Windows**

```powershell
git mv <old path> <new path>
```

**Why:** <reason>
````

## Blocked

For the executor, when the file no longer matches what the operation expects.

````markdown
#### Blocked — <short reason>

**Expected:** <required baseline content or landmark>

**Found:** <actual state>

**Why:** <risk of continuing>
````

## Completeness

- Every file in the diff appears in exactly one stage.
- Complete content: no pseudocode, no TODOs, no ellipses, no representative snippets, no prose
  standing in for code.
- Every page is complete.
- Every anchor counted and unique.
- Generated and copied files appear as commands, never as content, apart from a copy that differs
  from its skill's asset, which is reported to the user.
- Do not describe the plan's own fence mechanics in its prose. A sentence like "the wrapper below uses
  five backticks" is false the moment the file is reformatted, and the executor does not need it.

## Self-check before writing

The plan fails this format if any of these is true:

- Any line of four or more backticks followed by `text` appears in it.
- Any page payload's outer fence is not `markdown`, or has no more backticks than the deepest fence
  inside the payload.
- Any command or verification operation lacks either its `bash` or its `powershell` block.
- Any fenced block opens with no language tag.
- Any operation lacks its own heading.
- Any `Intent:`, `Find:`, `Why:`, or `Expected:` appears unbolded on its own line.
- Any `Find` was written without counting its occurrences in the baseline file.
- Any generated file's content, or any copied file's content that matches its skill's asset, appears
  as a payload.
- Any stage claims an intermediate state builds.
- The source plan carried an augmentation and `Corrected requirements` is missing, incomplete,
  anywhere other than directly under the objective, or not inside a `[!IMPORTANT]` admonition.
- Any part of the plan names a review pass, a finding, an audit lens, or an agent.
