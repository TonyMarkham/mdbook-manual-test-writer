AUDIT_LENS:
- verification-operations-security-and-order

BASELINE:
- a71102b26cdb9d6a6cd786604aad59f670b62cd5 (commit 0c18a2c, diff fingerprint 5ac6308daefd65b89fd2791cff32bf17453038ca)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-01-mdbook\.review\001\diff.patch (read in full; the 77 files under crates/ were also diffed file by file against mature-plan at d4f5797, see EVIDENCE)

DIRECTIVE_LEDGER:
- AGENTS.md "Work on this repository is done when `cargo build`, `cargo clippy` and `cargo test` exit 0" -> met. I ran all three myself, see VALIDATION_RUN.
- AGENTS.md "Declare each dependency once in the root `[workspace.dependencies]`. Crates use `{ workspace = true }` and `[lints] workspace = true`" -> met. Cargo.toml:17-26 and every crates/*/Cargo.toml. Cargo.lock is byte-identical to mp's.
- AGENTS.md "Clippy denies `unwrap_used`, `expect_used` and `panic`" -> met. Cargo.toml:28-35, and `cargo clippy --workspace --all-targets -- -D warnings` exits 0, including the new test modules.
- AGENTS.md "Each binary has its own `error/mod.rs` ... exported as `<Crate>Error` and `<Crate>Result`" -> met for all six binaries. The new variants in review/src/error/mod.rs (LayoutIncomplete, LayoutOverflow, LayoutTooLarge) carry an ErrorLocation, and the TryFromIntError is carried as `#[source]`.
- AGENTS.md "NEVER change anything under `submodules/`" -> nothing under submodules/ is in the diff.
- AGENTS.md / PLAN step 12 "`git status` shows only intended files, with nothing from `/target` or `.idea`" -> .gitignore:2 covers /target (`git check-ignore -v target/x`), and target/ does not show in `git status --porcelain`.
- PLAN "Do them in order. After each step that touches Rust, ... must exit 0" -> the diff is cumulative and nothing is committed, so the order of the steps can't be seen. The final state builds, lints and tests clean.
- PLAN step 1 (unchanged copy, then the rename, then removing opencode) -> met. `diff -r` against mp@d4f5797: the only differences are the mdbook-runtime.toml constants and doc comments, the opencode field and match arm removed in common/src/runtime.rs, and the copy.rs:21 doc comment.
- PLAN step 2 (one LENSES list, count-free text, convergence reason, grid) -> met in code. review/src/lens.rs imports common::passes::LENSES, and the grid is in review/src/grid/cell.rs.
- PLAN step 10 (settings) -> met. I diffed settings/claude/config.toml and prompts/*.txt against mp. The changes are exactly the ones step 10 lists.
- PLAN step 12 tests -> present. common/src/tests/lenses.rs and common/src/tests/provisioning.rs. All of them return Result.

COVERAGE:
- All 79 diffed paths. The crate sources were checked line by line against mp@d4f5797 with `diff -r` / `diff --strip-trailing-cr`. I read every changed hunk in the diff: common/src/{runtime,passes,lib}.rs, common/src/tests/*, herdr/src/{lib,direction,placement,split}.rs, review/src/{session,lens,config,main}.rs, review/src/error/mod.rs, review/src/grid/*, review/src/tests/*, aggregate/src/config.rs, address/src/main.rs, worktree/src/copy.rs, all *Cargo.toml, Cargo.lock, mdbook-runtime.toml, settings/claude/**, README.md and PLAN.md.
- For each changed behaviour, I looked for a test that would fail if it regressed (see MATERIAL_FINDINGS).
- Operations: renaming the runtime file (there was no previous runtime.toml in this repo, so nothing to migrate); the shipped `dangerously_approve = true`; the narrower `[worktree].delete` together with copy_to overwriting `.claude/settings.json`; the `commands` lists, which now ship empty; herdr `--ratio` formatting.
- Security and disclosure: error messages print local paths and the ErrorLocation source location to the operator's own terminal only, as mature-plan already does. No new network or authentication surface.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md (the plan): read in full. There is no aug-PLAN.md.
- .claude/references/review-contract.md (the binding contract): read

EVIDENCE:
- crates/review/src/grid/cell.rs:46-100 `grid()`: lens 0 takes the root pane, the root is split Down 0.5 for lens `top`, then each row's first pane is split Right with kept/held = (c-k)/(c-k+1). grid_splits.rs:17-58 checks the exact 8-lens sequence. grid_geometry.rs:66-98 runs every count from 2 to 9 through a split simulator (tests/rect.rs) and checks lens order and equal widths.
- crates/herdr/src/lib.rs:5386-5405 (diff lines) `start_agent` passes `--direction right|down --ratio <f64 Display>`. `herdr pane split --help` (herdr 0.8.2, read-only) shows `--ratio <FLOAT>` and `--direction [possible values: right, down]`. So a value like "0.6666666666666666" and both direction strings are valid input.
- Behaviour check, run from a scratchpad cwd so nothing was written to the tree: `aggregate` with `active = "opencode"` exits 1 with "Runtime `./mdbook-runtime.toml` has no `[opencode]` table for the active profile". With an `[opencode]` table present it exits 1 with "unknown field `opencode`, expected `active` or `claude`". From the worktree root, `./target/debug/aggregate -d <nonexistent>` exits 1 with "Directory ... not found". That shows the shipped mdbook-runtime.toml resolves to settings/claude/config.toml and loads.
- The provisioning tests pass, which means every copy_from_after_delete entry (the contract, plan-operation-format, 8 agents, 8 review skills, the 4 mdbook-* skills) resolves to a file. The `name:` frontmatter of mdbook-implement-plan, mdbook-aggregate-review, mdbook-address-findings and mdbook-write-plan matches the slash commands in settings/claude/prompts/*.txt line 1.
- I text-searched crates/ for any `runtime.toml` without the prefix, `opencode`, and the old skill names (rg; these are literal strings). None remain apart from the intended `mdbook-` forms.

VALIDATION_RUN:
- `git status --porcelain` at the start, and again before writing this report: identical.
- `cargo build` -> exit 0
- `cargo build --workspace --all-targets` -> exit 0
- `cargo clippy` -> exit 0
- `cargo clippy --workspace --all-targets -- -D warnings` -> exit 0
- `cargo test` -> exit 0. The common and review test binaries ran the new lens, provisioning and grid tests, and all passed.
- `cargo fmt --all --check` -> exit 0 (check only, no rewrite)
- `herdr --version`, `herdr pane split --help` -> exit 0 (read-only)
- `./target/debug/aggregate` three times as described under EVIDENCE -> exit 1 each, as expected. No herdr call is reached and nothing is written.
- No implementer validation report was provided, so there is no claimed result to compare against. None of my results contradicts anything in the diff (README.md:2467-2469 says `cargo test` checks the contract, every lens's files, and that each named file exists. That holds).

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- No test covers the runtime-file changes in step 1. The changed lines are crates/common/src/runtime.rs:14 (`FILE_NAME = "mdbook-runtime.toml"`), runtime.rs:76-86,101-106 (the `opencode` field and match arm removed, so any other `active` value is now an error), the six `RUNTIME_TOML_FILE_PATH` literals (address/src/main.rs:18, aggregate/src/main.rs:17, implement/src/main.rs:17, review/src/main.rs:24, worktree/src/main.rs:20, write/src/main.rs:20) and the shipped mdbook-runtime.toml. `common::runtime` has no test module, and nothing checks that the shipped mdbook-runtime.toml resolves to an existing settings/claude/config.toml, or that a constant still names the shipped file. I confirmed the current behaviour only by running the binary by hand (EVIDENCE).
  breaks: if FILE_NAME, one of the six duplicated literals, or the shipped file name drift apart (the rename this diff exists to make), every affected binary fails at startup with "Cannot read runtime". `cargo test`, which AGENTS.md makes the done gate, stays green. The operator finds out on the next run. The same goes for `[worktree]`'s own-runtime lookup through FILE_NAME, which would silently fall back to the general config.
- The review session's pane wiring has no test. The changed code is crates/review/src/session.rs:93-146: `from` is looked up as `panes[cell.from]` or the root pane, the pane id is filed under `panes[cell.lens]`, and lenses are re-zipped to pane ids for `Started`. The other changed code is crates/herdr/src/lib.rs `start_agent` (it splits from the caller's `pane_id` instead of always the root, with `--direction`/`--ratio`). The grid tests call `grid()`. They also lay the cells out with a test-only reimplementation (crates/review/src/tests/rect.rs:141-196, `lay_out`), not with session.rs, so the code that actually turns cells into herdr calls is never run by a test.
  breaks: a regression in session.rs, such as splitting every cell from `workspace.root_pane_id` (the pre-change behaviour) or filing a pane under the wrong lens, puts eight reviewers into squashed panes or the wrong grid positions, or aborts with LayoutIncomplete. That happens to the operator on the next `review` run, while `cargo test` stays green. PLAN step 12's "not part of done" real run is the only thing that would catch it.

MINOR_OPTIONAL_IGNORED:
- 5: the shipped `dangerously_approve = true` is unchanged from mp and documented in README.md:1323-1325 as "not a sandbox", but this run's sessions write pages whose commands change the machine, so instructions are the only guard; the `delete` comment at settings/claude/config.toml:10115 (diff line) says "Runs last", but three steps run after it (inherited from mp); temp-dir build output from eight reviewers per pass is never cleaned up; PLAN.md:329 and :523-525 have broken line wrapping; the runtime error for `active = "opencode"` says "no `[opencode]` table" when no such table could be accepted anyway.

NOT_VERIFIED:
- The diff looks incomplete for PLAN steps 3-9. `[review].exclude = [".claude"]` keeps all of `.claude/` out of it, but in this repository `.claude/references/mdbook-review-contract.md`, `mdbook-plan-operation-format.md`, the eight `audit-*` agents, the eight `review-*` skills and the four `mdbook-*` skills are the work itself. I expected them in the diff, and per the contract I did not review them. The only thing checked about them is the provisioning tests' proof that they exist as files, plus the four `name:` lines above. Their contents are unreviewed in this pass, by this lens and presumably by every other.
- PLAN.md itself is modified in the diff (the new "Naming" section and its knock-on edits). I could not tell whether the user or the implementer made that edit. In the model this repository copies, a plan is frozen and corrections go to an `aug-` file.
- Real herdr behaviour of the eight-pane grid (whether panes come out 88x36 on a 352x72 workspace, as PLAN step 2 says was measured) was not run. Creating workspaces changes machine state, and PLAN step 12 leaves this to the user's real run.
- The implementer's own validation claims: none were provided to check against.

ZERO_CHANGES_REQUIRED:
- no
