AUDIT_LENS:
- code-api-error-and-data-flow

BASELINE:
- a71102b26cdb9d6a6cd786604aad59f670b62cd5 (commit 0c18a2c9306d081f9c20864d1e815743004ba810)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-01-mdbook\.review\001\diff.patch (fingerprint 5ac6308daefd65b89fd2791cff32bf17453038ca), read in full: PLAN.md, Cargo.toml, Cargo.lock, README.md, crates/{address,aggregate,common,herdr,implement,review,worktree,write}/**, mdbook-runtime.toml, settings/claude/{config.toml,prompts/*.txt,worktree-settings.json}

DIRECTIVE_LEDGER:
- AGENTS.md "Declare each dependency once in the root [workspace.dependencies]... [lints] workspace = true" -> Cargo.toml and Cargo.lock are byte-identical to submodules/mature-plan's; crate manifests unchanged from mature-plan. Met.
- AGENTS.md "Clippy denies unwrap_used, expect_used and panic... Propagate errors instead" -> new code (crates/review/src/grid/cell.rs, crates/review/src/session.rs, crates/herdr/src/{placement,split,direction}.rs, new tests) uses checked_*/try_from/let-else and Result-returning tests; `cargo clippy --workspace --all-targets` 0 warnings. Met.
- AGENTS.md "Each binary has its own error/mod.rs: a thiserror Error enum whose variants carry an ErrorLocation and, where there is one, a #[source]" -> new ReviewError variants LayoutIncomplete, LayoutOverflow, LayoutTooLarge (crates/review/src/error/mod.rs:101-119) each carry `location: ErrorLocation`; LayoutTooLarge carries `#[source] TryFromIntError`. Met.
- AGENTS.md "Work on this repository is done when cargo build, cargo clippy and cargo test exit 0" -> all exit 0 (see VALIDATION_RUN). Met.
- AGENTS.md "NEVER change anything under submodules/" -> submodules/mature-plan at d4f5797, `git -C submodules/mature-plan status --porcelain` empty; nothing under submodules/ in the diff. Met.
- PLAN step 1 (copy unchanged; FILE_NAME and six RUNTIME_TOML_FILE_PATH -> mdbook-runtime.toml; remove opencode field + match arm; update Document doc comment; copy.rs doc example; mdbook-runtime.toml active = "claude", no [opencode]) -> crates/common/src/runtime.rs:14, :72-86, :106-110; all six crates/*/src/main.rs; crates/worktree/src/copy.rs:21; mdbook-runtime.toml. No remaining bare `runtime.toml` in crates (rg). Met.
- PLAN step 2 (LENSES as [&str; 8], single list, review/lens.rs uses common::passes::LENSES, count-free text at review/config.rs:50,:168, review/session.rs, address/main.rs:79; DEFAULT_CONVERGENCE_PASSES = 3 with new reason; Placement gains direction+ratio; start_agent splits from a caller-named pane; grid computed in review) -> crates/common/src/passes.rs:6-21, crates/review/src/lens.rs:10, crates/aggregate/src/config.rs:20-24, crates/herdr/src/lib.rs:95-143, crates/review/src/grid/cell.rs, crates/review/src/session.rs:69-147. Met.
- PLAN step 10 (prompts: slash commands renamed, placeholders unchanged; worktree-settings.json; config.toml delete/copy_from_after_delete/copy_to/commands/exclude/convergence) -> diffed against submodules/mature-plan/settings/claude: only the first line of four prompts changed; config.toml matches each bullet. Met.
- PLAN step 12 (tests: eight distinct hyphenated lowercase names; agent + review skill exist per lens; config names both plus mdbook-review-contract.md) -> crates/common/src/tests/lenses.rs, crates/common/src/tests/provisioning.rs. Met.

COVERAGE:
- Compared every file under crates/ against submodules/mature-plan/crates with `diff -rq` and `diff -u --strip-trailing-cr`. Changed: address/main.rs, aggregate/{config,main}.rs, common/{lib,passes,runtime}.rs, herdr/lib.rs, implement/main.rs, review/{config,error/mod,lens,main,session}.rs, worktree/{copy,main}.rs, write/main.rs; new: common/src/tests/*, herdr/src/{direction,placement,split}.rs, review/src/grid/*, review/src/tests/*. All other crate files identical to mature-plan.
- Public API: herdr::Placement changed from `split: bool` to `split: Option<Split>`, `alongside()` removed, `split_off(Direction, f64)` added, `focused()` now const + must_use; herdr::Direction and herdr::Split newly exported; herdr::start_agent parameter renamed root_pane_id -> pane_id with new semantics. Every caller in the workspace (address/aggregate/implement/write session.rs use Placement::focused(); review/session.rs uses focused/split_off) compiles and uses the new shape. herdr is a workspace-internal path crate, so no caller outside this workspace exists. review::lens::LENSES (pub const) removed; no remaining reference.
- Grid correctness traced by hand for n = 1, 2, 3, 8: n=8 produces lens0 root, lens4 Down 0.5 off lens0, lens3/2/1 Right 3/4, 2/3, 1/2 off lens0, lens7/6/5 likewise off lens4, giving four equal-width panes per row in lens order. Down split is made before any Right split, so it spans the full width.
- Error paths in review/session.rs: grid() errors before the workspace opens; free_names, any start_agent failure, a missing source pane, a missing name or slot, and any prompt_agent failure each close the workspace before returning. The second (prompt) loop indexes names[index] by lens, matching the per-lens filing in `panes`.
- Data flow of the runtime file: RUNTIME_TOML_FILE_PATH (./mdbook-runtime.toml) -> active_config -> [claude].config -> settings/claude/config.toml -> [worktree].destination -> <worktree>/mdbook-runtime.toml via FILE_NAME. `active = "opencode"` now returns Error::NoProfile; an `[opencode]` table is rejected by deny_unknown_fields.
- Provisioning data flow: copy_from_after_delete entries resolve from settings/claude to the repository's .claude/; the test resolves them the same way.
- README.md and PLAN.md prose checked against the code where it describes code: grid description, `-L`, lens list ownership, runtime lookup order, unknown-profile error, the cargo-test claim about the config. All match.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md (the plan): read in full
- aug-PLAN.md: absent (no augmentation)
- .claude/references/review-contract.md (binding contract): read

EVIDENCE:
- crates/review/src/grid/cell.rs:46-100 (`grid`), :103-111 (`share`). The ratio for the k-th split is kept/(kept+1) with kept running width-1..1, which equals the plan's (c-k)/(c-k+1).
- crates/review/src/session.rs:99-147 maps cells to panes by lens index. `cell.from` resolves through `panes.get(lens)`, so a split only ever uses a pane already made.
- crates/herdr/src/lib.rs:117-143 passes `--pane <pane_id> --direction <right|down> --ratio <f64 Display> --cwd ... --no-focus` and then starts the agent on the returned pane id. The non-split branch uses pane_id as given.
- crates/common/src/runtime.rs:106-110 has only the `claude` arm, and anything else goes to no_profile.
- Caller analysis: no code-index MCP tool was available to this reviewer. Callers were found with rg (`start_agent(`, `Placement::`, `alongside`, `LENSES`, `passes::`) and confirmed by the compiler: the whole workspace builds, so no stale caller remains in it.

VALIDATION_RUN:
- `cargo build` (workspace root): exit 0
- `cargo clippy --all-targets`: exit 0. Re-run as `cargo clippy --workspace --all-targets` after forcing a recheck of `common`: exit 0, 0 warning/error lines.
- `cargo test`: exit 0, with every result line `ok` and no failures. Grid tests (review/src/tests/grid_splits.rs, grid_geometry.rs) and common tests (lenses.rs, provisioning.rs) ran.
- `cargo fmt --check`: exit 0
- `git status --porcelain` before and after: identical, with the same 30 entries. Disclosure: to force clippy to recheck, I ran `touch -c crates/common/src/lib.rs`. That changed only its mtime, never its content. I then restored the original mtime (2026-12-01 13:56:05.417666000 -0500) with `touch -d`. Nothing else was written apart from this report.
- No implementer claim was available to compare against. Nothing I observed disagrees with a claimed result.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- none

MINOR_OPTIONAL_IGNORED:
- 10 minor:
  - 3 inherited prose inaccuracies copied unchanged from mature-plan: config.toml's `delete` comment "Runs last", README "Two herdr calls do it", and the flow diagram's unconditional "reindex" when commands ship empty.
  - 2 commented example `args = ["--agent", "mdbook-…"]` lines in config.toml that name agents which do not exist.
  - 2 wrapping nits: the address/main.rs comment re-wrap, and the PLAN.md broken wraps at the "Keep / §1" and "is / the" lines.
  - 2 test-coverage gaps. The herdr split argv and the session cell-to-pane wiring have no unit test. PLAN step 12 assigns that to the user's real run, so this is not raised as material. The runtime FILE_NAME rename and the rejection of opencode are also untested.
  - 1 design point inherited from mature-plan: the runtime file name is held in seven constants.

NOT_VERIFIED:
- The `.claude/` deliverables from PLAN steps 4-9 are not in the diff: the eight agents, eight review skills, the four mdbook-* skills, and mdbook-review-contract.md and mdbook-plan-operation-format.md in .claude/references/. The review's `exclude` keeps them out. The common provisioning tests depend on those files and pass in this tree. Their contents, and the README claims about them (for example what mdbook-review-contract.md names as normal), were not reviewed here.
- How herdr actually behaves with `pane split --direction down|right --ratio <f64>`: whether herdr 0.8.2 accepts a ratio printed as `0.6666666666666666`, and whether `--ratio` is the share the split pane keeps. This was not run, because it needs a herdr server. PLAN step 12 leaves it to the user's real run.
- PLAN.md is modified in the diff: a "Naming" section was added and steps 1 and 3-12 were reworded for the mdbook- prefix. There is no aug-PLAN.md, and I cannot tell from the tree whether the user asked for this edit. The code and config match the edited plan.
- No code-index MCP server was available, so caller analysis used rg plus a full-workspace compile instead of an index.

ZERO_CHANGES_REQUIRED:
- yes
