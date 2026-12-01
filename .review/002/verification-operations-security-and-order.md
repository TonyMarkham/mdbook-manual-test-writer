AUDIT_LENS:
- verification-operations-security-and-order

BASELINE:
- a71102b26cdb9d6a6cd786604aad59f670b62cd5 (commit 0c18a2c9306d081f9c20864d1e815743004ba810; diff fingerprint 2e26964da6e4a9ae0db3d064aeb117368c914aa9)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-01-mdbook\.review\002\diff.patch (read in full, lines 1-10608)

DIRECTIVE_LEDGER:
- AGENTS.md "Declare each dependency once in the root `[workspace.dependencies]`. Crates use `{ workspace = true }` and `[lints] workspace = true`." -> met. All eight crate Cargo.toml files in the diff use `{ workspace = true }` and `[lints] workspace = true`. Root Cargo.toml and Cargo.lock are byte-identical to D:\git\mature-plan at d4f5797.
- AGENTS.md "Clippy denies `unwrap_used`, `expect_used` and `panic`, and Rust denies `unused_must_use`. Propagate errors instead." -> met. Cargo.toml:719-725 holds the lints. New code (review/src/grid/cell.rs, herdr/src/{direction,placement,split}.rs, the common and review tests) has no unwrap, expect or panic. The tests return `Result`. `cargo clippy --all-targets` exits 0 with no warnings.
- AGENTS.md "Each binary has its own `error/mod.rs`: a `thiserror` `Error` enum whose variants carry an `ErrorLocation` and, where there is one, a `#[source]`." -> met for the new variants. review/src/error/mod.rs adds LayoutIncomplete, LayoutOverflow and LayoutTooLarge (the last with `#[source] TryFromIntError`), each with an ErrorLocation and a `#[track_caller]` constructor.
- AGENTS.md "Work on this repository is done when `cargo build`, `cargo clippy` and `cargo test` exit 0." -> met. See VALIDATION_RUN.
- AGENTS.md "NEVER change anything under `submodules/`" -> met. `git submodule status` shows d4f5797 (mature-plan) and 20fc1fb (mdbook-llm-tools). `git status --porcelain` in each submodule is empty.
- PLAN.md step 12 "Done when" -> cargo gates exit 0. Submodules are at their pinned commits and clean. `/target` and `/.idea` are covered by .gitignore:1-5.
- PLAN.md step 12 tests -> present. The LENSES count and format are in crates/common/src/tests/lenses.rs. The agent, skill and copy-list checks, including `mdbook-review-contract.md`, are in crates/common/src/tests/provisioning.rs. All of them return `Result`.
- PLAN.md step 1 (point the code at `mdbook-runtime.toml`, remove opencode) -> met. Checked by diffing against D:\git\mature-plan (see EVIDENCE). Tests in crates/common/src/tests/runtime.rs cover it.
- PLAN.md step 3 / step 10 (`[worktree].commands` and `[review].commands` ship empty, with the comment) -> met. See settings/claude/config.toml:10393-10399 and :10439-10453 in the diff.
- PLAN.md step 10 (prompts carry `/mdbook-*` slash commands) -> met. The prompt first lines match the `name:` frontmatter of .claude/skills/mdbook-{implement-plan,aggregate-review,address-findings,write-plan}/SKILL.md. I read the frontmatter only, as evidence for the prompt files.

COVERAGE:
- Every file in the diff: PLAN.md (modified), aug-PLAN.md, Cargo.toml, Cargo.lock, README.md, mdbook-runtime.toml, all eight crates, settings/claude/config.toml, the five prompt files and worktree-settings.json.
- I diffed every crate against D:\git\mature-plan\crates at d4f5797, ignoring line endings. Only these differ, so they are the changed behaviours:
  - RUNTIME_TOML_FILE_PATH in all six main.rs files, and common::runtime::FILE_NAME;
  - the opencode layer removed from common::runtime::Document and active_config;
  - common::passes::LENSES now holds eight names and is the only list. review/src/lens.rs imports it;
  - herdr::Placement now carries `Option<Split>` with a Direction and ratio. start_agent splits from the pane the caller names, and passes `--direction` and `--ratio`;
  - review/src/grid/cell.rs `grid()` is new, and review/src/session.rs now builds panes in grid order;
  - doc-comment and count-free wording edits.
  All other code is the same as mature-plan's apart from line endings.
- Which changed behaviours have a test that would fail if they regressed:
  - Runtime file name: covered. runtime.rs `given_the_repository_root_..._by_file_name` fails if FILE_NAME no longer names the shipped file. `given_every_binary_..._names_the_runtime_file` fails if any of the six RUNTIME_TOML_FILE_PATH literals drifts from FILE_NAME.
  - Opencode removal: covered. `given_an_opencode_table_...` expects Error::Parse. `given_active_opencode_without_a_table_...` expects Error::NoProfile.
  - Eight distinct, well-formed lens names: covered by lenses.rs.
  - Every lens has an agent and a review skill, and the shipped copy list names them and the contract: covered by provisioning.rs.
  - Grid layout: covered. grid_splits.rs pins all eight cells: lens, source pane, direction and ratio. grid_geometry.rs simulates the splits for 2..=9 lenses and checks lens-order placement and equal widths. The 0- and 1-lens cases are pinned.
  - session.rs passing each cell's source pane, and herdr::start_agent building `pane split --pane <id> --direction <d> --ratio <r>`: no unit test. Both call the live herdr CLI. PLAN.md step 12 "Not part of done" gives confirmation of the eight panes to the user's real run ("It is the only way to confirm eight herdr panes (step 2)"). I have therefore not raised this as a finding. See NOT_VERIFIED.
- Security and operations:
  - Nothing new is reachable from outside. All six binaries are local CLIs.
  - Error text is unchanged from mature-plan apart from the three new layout variants, which disclose only lens counts.
  - The operator-facing rename runtime.toml -> mdbook-runtime.toml is documented in README.md (Configuration, "Where the config comes from") and in mdbook-runtime.toml's header comment.
  - `[worktree].delete` no longer removes the whole of `.claude`, only agents, commands, hooks and settings.local.json. That is what plan step 10 asks for. copy_to still overwrites the target's `.claude/settings.json`, so hooks in the target's settings do not survive.
  - `dangerously_approve = true` ships in `[global]`, the same as mature-plan. README.md's "What this actually gives away" section states the exposure.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md (the plan): read
- aug-PLAN.md (the augmentation): read
- .claude/references/review-contract.md (the binding contract): read

EVIDENCE:
- `diff -r -u --strip-trailing-cr /d/git/mature-plan/crates crates -x target ...` produced 615 lines of real differences, all listed under COVERAGE. Without `--strip-trailing-cr` the diff is 4616 lines, because line endings differ only.
- `diff /d/git/mature-plan/Cargo.toml Cargo.toml` and the same for Cargo.lock: identical.
- `herdr --version` -> "herdr-win 2026.08.31.4 (Herdr 0.8.2)". `herdr pane split --help` lists `--direction <DIRECTION> [possible values: right, down]` and `--ratio <FLOAT>`, the flags start_agent now passes (crates/herdr/src/lib.rs, start_agent, diff lines 5598-5617). `split.ratio.to_string()` yields "0.75", "0.6666666666666666" and "0.5", all of which are plain floats.
- crates/review/src/grid/cell.rs `grid`: I checked by hand that for 8 lenses the cells are (0, root), (4, down 1/2 from 0), (3, 2, 1 right 3/4, 2/3, 1/2 from 0), and (7, 6, 5 right 3/4, 2/3, 1/2 from 4). That matches PLAN.md step 2 and grid_splits.rs.
- settings/claude/prompts/*-prompt.txt first lines vs `grep '^name:' .claude/skills/mdbook-*/SKILL.md`: mdbook-address-findings, mdbook-aggregate-review, mdbook-implement-plan and mdbook-write-plan all match.

VALIDATION_RUN:
- `cargo build` -> exit 0
- `cargo clippy` -> exit 0
- `cargo clippy --all-targets` -> exit 0, no warnings
- `cargo fmt --check` -> exit 0 (check only, nothing rewritten)
- `cargo test` -> exit 0. Every test in common (lenses, provisioning, runtime) and review (grid_splits, grid_geometry) passed. None failed and none were ignored.
- `git submodule status` -> d4f5797 and 20fc1fb. Each submodule's `git status --porcelain` is empty.
- I could not compare these results with the implementer's claims, because no implementer report was given to me. None of my results disagrees with the diff's own claims: README.md:2467-2469 says `cargo test` checks the contract, every lens's agent and skill, and that each listed file exists, and it does.
- Tree proof: `git status --porcelain` output was identical before and after. One disclosure: I ran `touch -c crates/common/src/lib.rs` by mistake. It changed that file's modification time and nothing else. The content is unchanged, the file is untracked, and the porcelain status is unchanged. Its only effect is that clippy rechecked `common`.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- none

MINOR_OPTIONAL_IGNORED:
- 6 minor findings:
  - two config changes have no test that would fail on regression: the `[worktree].delete` list (a revert to `./.claude` would delete the target's mdbook skills) and the four prompt slash commands, which are correct today;
  - a commented example in settings/claude/config.toml (`# args = ["--agent", "mdbook-aggregate-review"]`) names a skill, not an agent. The same shape is inherited from mature-plan;
  - README.md:1503-1504 says the typo check "is also checking that the slash command exists". This is inherited wording. The provisioning test is what actually checks it;
  - in PLAN.md, the hunks at :341 and :524 leave "Keep" and "the" alone on their own lines;
  - the unknown-lens rejection in `lens::chosen` is untested. Only the list it checks against changed.

NOT_VERIFIED:
- The diff looks incomplete, and this is the item that matters most. PLAN.md steps 4-9 produce files under `.claude/`, and none of them is in the diff:
  - `.claude/references/mdbook-review-contract.md` and `.claude/references/mdbook-plan-operation-format.md`;
  - the eight `.claude/agents/audit-<lens>.md` files;
  - the eight `.claude/skills/review-<lens>/SKILL.md` files;
  - `.claude/skills/mdbook-{implement-plan,aggregate-review,address-findings,write-plan}/SKILL.md`.

  They are untracked in the worktree and are left out of the diff by the review run's `.claude` exclusion. So no lens has reviewed the content of the plan's step 4-9 deliverables. I did not review them either, as the scope rule requires.

  This also creates an ordering dependency. Three tests in the diff, in crates/common/src/tests/provisioning.rs, pass only because those out-of-diff files exist in this worktree:
  - `given_every_lens_when_looking_for_its_agent_and_review_skill_then_both_exist`;
  - `given_the_shipped_config_when_resolving_what_it_copies_then_every_entry_is_a_file`;
  - and, through the agent and skill names, `..._names_the_contract_and_every_lens`.

  If a plan is written from this diff alone, carrying it out would leave a repository where those tests fail and the reviewers have no contract. That would break AGENTS.md's done gate, `cargo test` exiting 0. Whether the `.claude` exclusion should hide this work is for the user to decide. I cannot settle it from the diff.
- Live herdr behaviour of the grid is not verified: that `--ratio` is the share the split pane keeps, and that a new pane lands directly right of or below its source pane. Checking it would mean creating herdr workspaces on this machine. PLAN.md step 12 gives it to the user's real run. I confirmed only that herdr 0.8.2 accepts the flags.
- The per-step gate is not verified: PLAN.md "After each step that touches Rust, `cargo build`, `cargo clippy` and `cargo test` must exit 0", and step 1's gate on the unmodified copy. Nothing is committed, so only the final state can be checked.
- I cannot tell who made the PLAN.md edit that is in the diff. aug-PLAN.md:5-16 records the renames as a decision the user confirmed.
- `mdbook build` and `runbook check` do not apply. The diff contains no mdBook.

ZERO_CHANGES_REQUIRED:
- unclear. Nothing blocking or material is in the diff, and every gate exits 0. But the plan's step 4-9 deliverables under `.claude/` are outside the diff and unreviewed, and three provisioning tests in the diff depend on them. A `yes` from this lens would certify a tree whose largest part no reviewer has seen.
