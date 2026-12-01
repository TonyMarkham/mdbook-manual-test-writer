AUDIT_LENS:
- code-api-error-and-data-flow

BASELINE:
- a71102b26cdb9d6a6cd786604aad59f670b62cd5

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-01-mdbook\.review\002\diff.patch (fingerprint 2e26964da6e4a9ae0db3d064aeb117368c914aa9), read in full

DIRECTIVE_LEDGER:
- AGENTS.md "Declare each dependency once in the root `[workspace.dependencies]`. Crates use `{ workspace = true }` and `[lints] workspace = true`." -> Cargo.toml and all eight crates/*/Cargo.toml comply. No new dependency was added.
- AGENTS.md "Clippy denies `unwrap_used`, `expect_used` and `panic`, and Rust denies `unused_must_use`. Propagate errors instead." -> Cargo.toml [workspace.lints] is unchanged from mp. New code (crates/review/src/grid/mod.rs, crates/review/src/session.rs, crates/herdr/src/{direction,placement,split}.rs, every tests/ module) uses checked arithmetic and `Result`. `cargo clippy --workspace --all-targets` exits 0.
- AGENTS.md "Each binary has its own `error/mod.rs`: a `thiserror` `Error` enum whose variants carry an `ErrorLocation` and, where there is one, a `#[source]`." -> The new variants in crates/review/src/error/mod.rs (`LayoutIncomplete`, `LayoutOverflow`, `LayoutTooLarge` with `#[source] TryFromIntError`) comply, and so do their `#[track_caller]` constructors.
- AGENTS.md "Work on this repository is done when `cargo build`, `cargo clippy` and `cargo test` exit 0." -> All three exit 0 (see VALIDATION_RUN).
- AGENTS.md "NEVER change anything under `submodules/`." -> I only read them. `diff -r` against submodules/mature-plan was used for comparison.
- PLAN.md step 1 (FILE_NAME, six RUNTIME_TOML_FILE_PATH, opencode removal, copy.rs doc, mdbook-runtime.toml) -> crates/common/src/runtime.rs:14,72-118 and crates/*/src/main.rs comply, crates/worktree/src/copy.rs:21 complies, and mdbook-runtime.toml has `active = "claude"` with no [opencode] table.
- PLAN.md step 2 code changes -> common::passes::LENSES is `[&str; 8]` in the table's order (crates/common/src/passes.rs:12-21). lens.rs uses common::passes::LENSES. The "three" texts in review/config.rs:50,168, review/session.rs and address/main.rs:79-80 are count-free. aggregate DEFAULT_CONVERGENCE_PASSES keeps 3 with the new reason. Placement now carries direction and ratio, start_agent splits from a pane the caller names, and session.rs computes the grid through grid::grid.
- PLAN.md step 10 (prompts, config.toml, worktree-settings.json) -> diffing against submodules/mature-plan/settings/claude/prompts shows that only the four slash commands changed. config.toml has an empty `commands` in [worktree] and [review], the new delete list, the full copy_from_after_delete list and a commented runbook copy_to entry.
- PLAN.md step 12 tests -> present: crates/common/src/tests/{lenses,provisioning,runtime}.rs.

COVERAGE:
- Rust, compared line by line against submodules/mature-plan (diff -r): every crate. The real deltas are crates/common/src/{lib,passes,runtime}.rs and tests/*; crates/herdr/src/{lib,direction,placement,split}.rs; crates/review/src/{lens,config,main,session}.rs, error/mod.rs, grid/{mod,cell}.rs and tests/*; the RUNTIME_TOML_FILE_PATH line in each of the six main.rs; and comments in aggregate/config.rs, address/main.rs and worktree/copy.rs. The other crate files are byte-identical copies apart from LF normalisation (passes.rs and session.rs show as whole-file diffs only because mp has CRLF).
- Public API: herdr::Placement (`split: bool` became `split: Option<Split>`, `alongside()` was removed and `split_off()` added), plus the new herdr::Direction and herdr::Split, and the `start_agent` parameter `root_pane_id` renamed to `pane_id`. Callers: implement, address, aggregate and write session.rs all call `Placement::focused()` with `root_pane_id`, and review/session.rs uses both constructors. The whole workspace compiles. herdr is a path-only crate, so nothing outside this workspace can call it.
- Error and data flow in review::session::start: the grid is computed before the workspace opens (so an Err leaves nothing to close); every Err after `open_workspace` calls `herdr::close`; panes are filed by `cell.lens` and looked up by `cell.from`; `names` has length lenses.len() from free_names, so the `names[index]` in the prompt loop is in bounds.
- grid::grid traced for counts 0, 1, 2, 3 and 8: lens order, `from` always an already-made pane, ratios (c-k)/(c-k+1). The `checked_sub`/`checked_add` failure paths can't be reached at realistic counts.
- Runtime lookup: active_config and config_path, and FILE_NAME used for the in-worktree candidate.
- Config and provisioning data flow: copy_from_after_delete entries resolved through worktree::copy::landing_place (`../../.claude/...` lands at `.claude/...`), and copy_to for the settings and runbook binary.
- README.md: I checked its claims about code against the code: the grid description, runtime lookup order, the profile error, sh/pwsh in common::run, commands shipping empty, the "only list" of lenses, and what cargo test checks.
- PLAN.md and aug-PLAN.md were read, as was the Cargo.lock dependency set.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md (plan): read
- aug-PLAN.md (augmentation): read

EVIDENCE:
- `diff -r submodules/mature-plan/crates crates` limits the code delta to the files listed under COVERAGE.
- crates/review/src/session.rs:94-148 is the grid-driven pane creation; crates/herdr/src/lib.rs:120-143 builds the split with `--direction` from `Direction::as_str` (crates/herdr/src/direction.rs:13-18) and `--ratio` from `split.ratio.to_string()`.
- The grid tests (crates/review/src/tests/grid_splits.rs, grid_geometry.rs via tests/rect.rs::lay_out) work on the `Direction` enum and the `Cell` values that `grid()` returns. They never touch `Direction::as_str`, the argument vector `start_agent` builds, or session.rs's mapping from Cell to Placement and pane id.
- Text search (rg, not an index; no MCP index servers were available to this session) for Placement/start_agent/alongside across crates/: the only callers are the five session.rs files. A clean `cargo build --workspace` confirms it.

VALIDATION_RUN:
- `cargo build --workspace`: exit 0
- `cargo clippy --workspace --all-targets`: exit 0, no warnings
- `cargo test --workspace`: exit 0. The common tests (lenses, provisioning, runtime) and the review tests (grid_splits, grid_geometry) all ran and passed.
- `cargo fmt --all -- --check`: exit 0
- `git status --porcelain` before and after: identical. The tree is unchanged, and the only file I wrote is this report.
- No implementer claim was provided to me, so there is nothing to compare against.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- No test fails if the herdr side of the new grid regresses. Two places are uncovered: `herdr::Direction::as_str` (crates/herdr/src/direction.rs:13-18) and the `pane split ... --direction <d> --ratio <r>` arguments that `start_agent` builds (crates/herdr/src/lib.rs:120-139). The same goes for review::session::start turning each `Cell` into a `Placement` and filing pane ids by lens (crates/review/src/session.rs:94-131). Every existing grid test stops at `grid()`'s output and checks it against the `Direction` enum, so swapping "right" and "down", dropping `--ratio`, or looking up `from` in the wrong vector would all leave `cargo test` green. PLAN.md:534-536 leaves confirming the eight panes to a real run, but that is a manual check, not a regression test. A unit test of `Direction::as_str`, plus moving the split arguments into a pure function and testing it, would cover the string half without needing herdr.
  breaks: whoever runs `review` after a regression in these lines. The eight reviewer panes come out stacked or mis-sized, which is the "1, 1, 2, 4 ... columns" failure step 2 exists to fix, and nothing shows it until a live run against herdr.
  rule: review contract, "it leaves a changed behaviour with no test that would fail if that behaviour regressed".

MINOR_OPTIONAL_IGNORED:
- 5 minor:
  - The grid/mod.rs:38 and README "two rows of ceil(n/2)" wording is loose for odd counts (the bottom row has floor(n/2)). In practice n is only 1 or 8.
  - `layout_incomplete(cell.lens)` names the lens being made when the missing pane is `from`'s.
  - The new error messages start lowercase while the existing variants are capitalised.
  - The README "The two libraries" says `common::run` is the only fallible part, overlooking `common::runtime::Error`. This was carried over from mp.
  - PLAN.md has stray line breaks ("Keep" alone at :341, "the" alone at :524).

NOT_VERIFIED:
- The diff leaves out all of `.claude/`. PLAN.md steps 4-9 create `.claude/references/mdbook-review-contract.md`, `mdbook-plan-operation-format.md`, eight `.claude/agents/audit-*.md`, eight `.claude/skills/review-*/SKILL.md` and the four `.claude/skills/mdbook-*/SKILL.md`, and none of them is in the diff (the shipped `exclude = [".claude"]`). Their contents are unreviewed by this lens. The only check on them is that the provisioning tests show they exist and are named in copy_from_after_delete.
- I couldn't confirm that herdr accepts `--ratio` as `f64::to_string()` produces it (for example "0.6666666666666666"), or that `--ratio` is the share the split pane keeps. That needs a running herdr server, and PLAN.md:534-536 leaves it to the user's real run.
- PLAN.md itself is modified against the baseline, and aug-PLAN.md says the "Naming" section replaced an earlier version. From the tree I can't tell whether those edits predate the loop (allowed by decision 3) or were made inside it. That question belongs to plan-fidelity, not this lens.

ZERO_CHANGES_REQUIRED:
- no
