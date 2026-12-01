AUDIT_LENS:
- repo-directives-and-architecture

BASELINE:
- a71102b26cdb9d6a6cd786604aad59f670b62cd5 (commit 0c18a2c, diff fingerprint 5ac6308daefd65b89fd2791cff32bf17453038ca)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-01-mdbook\.review\001\diff.patch (10395 lines, 79 files: PLAN.md modified, 78 new)

DIRECTIVE_LEDGER:
- AGENTS.md "NEVER change anything under `submodules/`" -> kept. `git submodule status` shows d4f5797 (mature-plan) and 20fc1fb (mdbook-llm-tools), the commits PLAN.md names, and `git -C <each> status --porcelain` printed nothing for either. No submodule path is in the diff.
- AGENTS.md Code "Declare each dependency once in the root `[workspace.dependencies]`. Crates use `{ workspace = true }` and `[lints] workspace = true`" -> kept. Cargo.toml and Cargo.lock are byte-identical to mp:'s. Every crate Cargo.toml is unchanged from mp:. The new tests use only deps their crates already declare (`toml` in common).
- AGENTS.md Code "Clippy denies `unwrap_used`, `expect_used` and `panic` ... Propagate errors instead" -> kept. New code (review/src/grid/cell.rs, herdr placement/split/direction, all tests) uses checked arithmetic, `try_from` and `Result`-returning tests. `cargo clippy --all-targets` exit 0.
- AGENTS.md Code "Each binary has its own `error/mod.rs`: a `thiserror` `Error` enum whose variants carry an `ErrorLocation` and, where there is one, a `#[source]`" -> kept. The new crates/review/src/error/mod.rs variants `LayoutIncomplete`, `LayoutOverflow` and `LayoutTooLarge` each carry `location: ErrorLocation`. `LayoutTooLarge` carries `#[source] TryFromIntError`.
- AGENTS.md "Work on this repository is done when `cargo build`, `cargo clippy` and `cargo test` exit 0" -> met (see VALIDATION_RUN).
- AGENTS.md "Checks Inside a Run" / PLAN.md step 3 config row -> kept. settings/claude/config.toml `[worktree].commands = []` and `[review].commands = []`, each with the index-rebuilds-only comment and the sh/pwsh note.
- AGENTS.md "Get the user's buy-in before acting on anything beyond exactly what they asked for." -> NOT shown to be met for the PLAN.md rewrite. See MATERIAL 1.
- AGENTS.md "Say exactly what is true: no more, no less." -> broken by one PLAN.md sentence. See MATERIAL 2.
- AGENTS.md "Finish the whole job" / "When you add or change a rule, fixing everything in the repository that breaks it is part of the same request" -> met for the in-diff files. No unprefixed `runtime.toml`, `implement-plan`, `aggregate-review`, `address-findings`, `write-plan`, `review-contract.md` or `plan-operation-format.md` is left in README.md, settings/, crates/ or mdbook-runtime.toml (rg; the only hits are PLAN.md's `mp:` paths and its rationale line :29).
- AGENTS.md Memory / Asking Questions / Replies -> not applicable to a diff.
- PLAN.md step 1 (copy unchanged; rename runtime; drop opencode) -> met. `diff -r` against submodules/mature-plan finds differences only in the files steps 1, 2 and 12 name. FILE_NAME in common/src/runtime.rs:14 and RUNTIME_TOML_FILE_PATH in all six main.rs are now `mdbook-runtime.toml`. The `opencode` field and match arm are gone, and the `Document` doc comment was rewritten. copy.rs:21 now says `settings/claude/`. mdbook-runtime.toml has `active = "claude"` and no `[opencode]` table.
- PLAN.md step 2 (one lens list; count-free text; convergence reason; grid; herdr Placement) -> met. common/src/passes.rs:12 `LENSES: [&str; 8]` is the only list, and review/src/lens.rs:10 imports it (rg finds the lens names only in passes.rs). config.rs:50/:168, session.rs and address/main.rs:79 are now count-free. aggregate/src/config.rs:22-23 gives the new reason. herdr `Placement.split: Option<Split>` and `start_agent(pane_id, ..)` match the plan, and review/src/session.rs builds its panes from `grid()`. The dependency direction is unchanged: review -> herdr, review -> common, and herdr has no dependency on common.
- PLAN.md step 10 (settings) -> met. All five prompts differ from mp: only in the four renamed slash commands, and review-prompt.txt is identical. worktree-settings.json is `{ "enabledMcpjsonServers": [] }`. config.toml has the new delete list, all 22 copy_from_after_delete entries, the commented runbook copy_to entry, `exclude` unchanged, and `convergence_passes = 3` with the new reason.
- PLAN.md step 11 (README) -> met in structure. The opencode section is removed, the eight-lens table is present, the prerequisites are under "A target repository", and "Getting them into a worktree" has the new delete list and the runbook binary.
- PLAN.md step 12 (tests; done criteria) -> met. common/src/tests/{lenses,provisioning}.rs and review/src/tests/* return Result. The submodules are at the pinned commits and clean.
- PLAN.md steps 4-9 (contract, agents, review skills, mdbook-implement-plan, mdbook-aggregate-review, mdbook-address-findings, mdbook-write-plan, format) -> outside this diff (everything under `.claude` is excluded). See NOT_VERIFIED.

COVERAGE:
- PLAN.md hunks (Naming section; decision 2; "Assumed without asking"; steps 1, 3, 5-10, 12).
- Cargo.toml, Cargo.lock, all 8 crate manifests, and every .rs file in the diff. I checked that the 78 new files in the diff are byte-identical (CR-insensitive) to the worktree files, then compared the worktree crates/, settings/claude/ and runtime file against submodules/mature-plan (= mp: at d4f5797). I read every hunk that differs from mp: in full: address/main.rs, aggregate/{config,main}.rs, common/{lib,passes,runtime}.rs, common/src/tests/*, herdr/{lib,direction,placement,split}.rs, implement/main.rs, review/{config,lens,main,session}.rs, review/src/error/mod.rs, review/src/grid/{mod,cell}.rs, review/src/tests/*, worktree/{copy,main}.rs, write/main.rs. The rest of each crate is verbatim mp:.
- README.md, in full (all 1780 lines in the diff).
- mdbook-runtime.toml, settings/claude/config.toml, the five prompts, worktree-settings.json.
- Callers of the changed herdr API: `Placement::focused()` in implement/aggregate/address session.rs, and the removed `Placement::alongside()` (no remaining caller; the build passes).

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md (the plan): read in full. No aug-PLAN.md exists.
- .claude/references/review-contract.md (the contract this lens is bound by): read
- submodules/mature-plan/.claude/skills/implement-plan/SKILL.md: read, for the implementer's rule on design authorities.

EVIDENCE:
- Live repo D:/git/mdbook-manual-test-writer: `git status --porcelain` is empty, and its PLAN.md differs from the worktree's. So the PLAN.md edit was made inside the worktree during this run. It was not carried in from the live repository.
- Worktree .claude/skills contains both mature-plan's `implement-plan/` (harness copy, dated 2026-09-10) and this repo's `mdbook-implement-plan/`. .claude/references holds both `review-contract.md` and `mdbook-review-contract.md`. This confirms the collision the Naming section describes.
- `diff -rq submodules/mature-plan/crates crates`: differences are limited to the files listed under COVERAGE.
- `diff Cargo.toml` / `diff Cargo.lock` against mp:: identical.

VALIDATION_RUN:
- `cargo build` -> exit 0
- `cargo clippy` -> exit 0
- `cargo clippy --all-targets` -> exit 0
- `cargo test` -> exit 0 (every result line `ok`, 0 failed)
- `cargo fmt --all -- --check` -> exit 0
- `git submodule status`; `git -C submodules/<each> status --porcelain` -> both at pinned commits, both clean
- `git status --porcelain` before and after this review -> identical (compared with `diff`)
- No disagreement with a claimed result: the diff carries no implementer report to compare against.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- 1. PLAN.md:27-45 and :130-133 (diff lines 22-70). The change rewrites the plan it is judged against. Nothing in the tree records that the user asked for this. The baseline plan said: "Assumed without asking, because each is the smaller change: the six binaries keep their names, and so do the skills `implement-plan`, `aggregate-review`, `address-findings` and `write-plan`. Their contents change; their names and slash commands don't." The edit reverses that. It adds a new "Naming" section that renames `runtime.toml`, four skills and two references, and rewrites steps 1, 3 and 5-12 to match. That section is not among the "Decisions" the plan says "The user has confirmed". There is no aug-PLAN.md, and the live repository's PLAN.md is unchanged, so the edit was made in this worktree. The rename itself is well grounded: mature-plan's harness copies `.claude/skills/implement-plan/` and reads `<worktree>/runtime.toml`, and both would have collided. What is missing is any record of the user's agreement.
  breaks: if the user did not approve the rename, every lens is now checking the implementation against a plan the implementer rewrote. That hides the deviation from plan-fidelity checks, as this README's own words put it: "changing it turns a deviation into an agreement nobody made" (README.md "The plan augmentation"). `write` also turns the PLAN.md hunk into an operation against the live repository's PLAN.md, so the unconfirmed decision reaches the user's live plan as settled. If the user did approve, recording that (for example under "Decisions") clears this.
  rule: AGENTS.md "Get the user's buy-in before acting on anything beyond exactly what they asked for." mp:.claude/skills/implement-plan/SKILL.md §5: "Design authorities ... Do not edit those without being asked."

- 2. PLAN.md:44-45 (diff lines 43-44): "The crate and binary names, `settings/`, and the eight lens skills and agents keep their names: none of them matches a path of mature-plan's." That is false as written. `settings/claude/config.toml`, `settings/claude/prompts/*.txt` and every `crates/<name>/...` path exist at the same path in mature-plan (e.g. submodules/mature-plan/settings/claude/config.toml, submodules/mature-plan/crates/review/src/session.rs). They are safe for a different reason: the Naming rule's own first sentence (PLAN.md:29) limits the collision to what mature-plan reads from the worktree, which is `runtime.toml` and `.claude/`.
  breaks: anyone using this plan to decide whether a new file needs the `mdbook-` prefix applies the stated test ("matches a path of mature-plan's"). That test gives the wrong answer for settings/ and crates/ and does not name the real criterion. A future file under `.claude/` or a new root-level runtime file could be judged safe or unsafe for the wrong reason.
  rule: AGENTS.md "Say exactly what is true: no more, no less. Don't claim more than the sources support".

- 3. Changed behaviour with no test that would fail if it regressed (outside this lens's emphasis, recorded for coverage):
  (a) crates/common/src/runtime.rs:104-110: `active = "opencode"` is now rejected, and the runtime file is `mdbook-runtime.toml` (FILE_NAME :14). No test pins either. Reverting FILE_NAME to `runtime.toml` would bring back exactly the collision the Naming section exists to prevent, and nothing would fail.
  (b) crates/herdr/src/lib.rs:120-138: `start_agent` now passes `--direction <dir> --ratio <f64::to_string>` to `herdr pane split`. No test covers the argv.
  (c) crates/review/src/session.rs:97-147: no test covers how grid cells are mapped onto pane ids (`cell.from` -> `panes[..]`). The grid itself is covered by review/src/tests/grid_splits.rs and grid_geometry.rs.
  breaks: a regression in any of these goes unnoticed until a real run, either as mature-plan's runtime file being read, or as panes split wrongly or failing in herdr.

MINOR_OPTIONAL_IGNORED:
- 6 minor, by category:
  - PLAN.md reflow damage (:141-142 "Keep" alone on a line, :523-525 "is / the", and :329 over-long);
  - commented `args = ["--agent", "mdbook-aggregate-review"]` and `"mdbook-address-findings"` in config.toml name agents that do not exist (carried over from mp:);
  - README "Three behaviours worth knowing, the same in both:" left over from mp:, though five tools take `--close`;
  - shape: `grid()` lives in review/src/grid/cell.rs, and herdr's `Placement` was split into three new files where the plan said "the rest of the herdr crate is unchanged";
  - the new review error messages start lowercase while the existing ones are capitalized;
  - `RUNTIME_TOML_FILE_PATH` in six main.rs duplicates `common::runtime::FILE_NAME` (carried over from mp:, and the plan keeps it).

NOT_VERIFIED:
- PLAN.md steps 4-9 are not in the diff, because `.claude` is excluded. That covers .claude/references/mdbook-review-contract.md, mdbook-plan-operation-format.md, the eight audit-<lens>.md agents, the eight review-<lens> skills, and the four mdbook-* skills. I expected them as the bulk of the plan's deliverable, and I did not review their content. `cargo test` (common/src/tests/provisioning.rs) shows that the agent and review-skill files exist and that config.toml names each lens's files and the contract. That is all that was verified about them.
- Whether the user directed the PLAN.md rewrite (MATERIAL 1). The tree holds no record of it either way.
- herdr accepting `--ratio` values such as `0.6666666666666666`, and the eight-pane layout in a real workspace. Checking either means running herdr, which changes machine state. The plan also leaves this to the user.

ZERO_CHANGES_REQUIRED:
- no
