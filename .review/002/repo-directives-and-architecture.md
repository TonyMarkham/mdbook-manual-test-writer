AUDIT_LENS:
- repo-directives-and-architecture

BASELINE:
- a71102b26cdb9d6a6cd786604aad59f670b62cd5 (commit 0c18a2c)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-01-mdbook\.review\002\diff.patch (fingerprint 2e26964da6e4a9ae0db3d064aeb117368c914aa9), read in full

DIRECTIVE_LEDGER:
- AGENTS.md "NEVER change anything under `submodules/`" -> held. The diff has no path under submodules/. `git submodule status` shows d4f5797 (mature-plan) and 20fc1fb (mdbook-llm-tools), and `git -C <submodule> status --porcelain` is empty for both.
- AGENTS.md "Declare each dependency once in the root `[workspace.dependencies]`. Crates use `{ workspace = true }` and `[lints] workspace = true`" -> held. Cargo.toml, Cargo.lock and all eight crates/*/Cargo.toml are byte-identical to mature-plan d4f5797's. No new dependency anywhere. The common tests' `toml::Table` use goes through common's existing `toml` dependency.
- AGENTS.md "Clippy denies `unwrap_used`, `expect_used` and `panic` ... Propagate errors instead" -> held. Every new test returns `Result<(), String>`. `cargo clippy --all-targets` exits 0.
- AGENTS.md "Each binary has its own `error/mod.rs`: a `thiserror` `Error` enum whose variants carry an `ErrorLocation` and, where there is one, a `#[source]`" -> held. The new crates/review/src/error/mod.rs variants `LayoutIncomplete`, `LayoutOverflow` and `LayoutTooLarge` each carry `location: ErrorLocation`, and `LayoutTooLarge` carries `#[source] TryFromIntError`. Exports are still `ReviewError`/`ReviewResult`.
- AGENTS.md "Work on this repository is done when `cargo build`, `cargo clippy` and `cargo test` exit 0" -> held. All three exit 0 (see VALIDATION_RUN).
- AGENTS.md "a new file is ignored or not on purpose" / "nothing from `/target` or `.idea`" (also PLAN.md step 12, "Done when") -> held. .gitignore covers /target, /.idea, /.soul, /.refactor-radar and /.claude/settings.local.json. No build output is in the diff.
- AGENTS.md Memory, Asking Questions and Replies -> not applicable to the files under review.
- Explicit user directive: PLAN.md "Naming" (confirmed by aug-PLAN.md:5-16) -> held. mdbook-runtime.toml exists, and `FILE_NAME` in crates/common/src/runtime.rs:14 and `RUNTIME_TOML_FILE_PATH` in all six crates/*/src/main.rs name it. The only remaining bare `runtime.toml` mentions (README.md:191 and mdbook-runtime.toml:8) deliberately refer to mature-plan's file. All four prompts carry `/mdbook-*` slash commands. copy_from_after_delete names `mdbook-review-contract.md`, `mdbook-plan-operation-format.md` and the four `mdbook-*` skills.
- aug-PLAN.md:18-30 (why crates, `settings/` and the lens names keep theirs) -> held. The crate names, `settings/claude/` and the eight lens names are unprefixed.
- PLAN.md step 1 (copy unchanged; then point at mdbook-runtime.toml; drop opencode) -> held. The crates differ from mature-plan's only where steps 1, 2 and 12 say. `Document` has no `opencode` field and `active_config` no `opencode` arm (runtime.rs:72-111). The doc comment no longer says "these two layers". copy.rs:21 names `settings/claude/`. mdbook-runtime.toml has `active = "claude"`, has no `[opencode]` table and has no switching comment.
- PLAN.md step 2, code changes -> held. `common::passes::LENSES` is `[&str; 8]` with the eight names in table order. crates/review/src/lens.rs keeps no second copy (`use common::passes::LENSES`). Both "three" doc comments are gone. review/config.rs:50/:168, review/session.rs ("some of the lenses") and address/main.rs:79 are count-free. `DEFAULT_CONVERGENCE_PASSES` stays 3 with the new reason. `herdr::Placement` gains the direction and ratio (`split: Option<Split>`), and `start_agent` splits from a pane the caller names. review/src/grid computes the 2-row grid.
- PLAN.md step 2, "The rest of the `herdr` crate is unchanged" -> held in substance. The only herdr changes are `Placement` and `start_agent`, plus the new `Direction` and `Split` types they need, each now in its own file (direction.rs, placement.rs, split.rs). The move out of lib.rs is a shape choice, counted under minor.
- PLAN.md step 3 settings row ("`[worktree].commands` and `[review].commands` ship empty, with a comment") -> held (settings/claude/config.toml, both `commands = []` with the comment).
- PLAN.md step 10 -> held. The prompts differ from mature-plan's only in their slash commands. worktree-settings.json is `{ "enabledMcpjsonServers": [] }`. `reference_docs = ["AGENTS.md"]`. `delete` is the four `.claude` paths and not `./.claude`. The runbook `copy_to` entry is commented out. The commands comment covers sh -c/pwsh. `exclude = [".claude"]` is kept. `convergence_passes = 3` carries the reason.
- PLAN.md step 11 (README from mp:README.md, keeping its shape) -> held. Its section headings follow mp:README.md. The `par` block has eight reviewers. "The eight lenses" is the step 2 table. "Reviewers run the checks" is step 3. The opencode/GLM section is gone, and so is "Test counts are not evidence". "Getting them into a worktree" has the new delete list and the runbook binary. "A target repository" holds the prerequisites.
- PLAN.md step 12 tests -> held. crates/common/src/tests/lenses.rs checks eight distinct, hyphenated lowercase names. crates/common/src/tests/provisioning.rs checks that each agent and review skill exists from `CARGO_MANIFEST_DIR`, that copy_from_after_delete names them and `mdbook-review-contract.md`, and that every entry resolves to a file.
- PLAN.md steps 4-9 (contract, agents, review skills, four mdbook- skills, plan format under .claude/) -> not reviewable. See NOT_VERIFIED.

COVERAGE:
- All 70 files in the diff: PLAN.md (modified), Cargo.toml, Cargo.lock, README.md, aug-PLAN.md, mdbook-runtime.toml, every file under crates/ (address, aggregate, common incl. tests/, herdr incl. direction/placement/split, implement, review incl. grid/ and tests/, worktree, write) and every file under settings/claude/.
- Compared the crates, Cargo files, settings and runtime file with mature-plan at d4f5797, exported read-only via `git -C D:/git/mature-plan archive d4f5797` into the scratchpad. Every difference is listed in the ledger above.
- Dependency direction: there are no new crate edges. review -> common (LENSES) and review -> herdr (Direction, Split) both already existed. Nothing points from a library back to a binary, apart from common's unit tests, which read binaries' main.rs as text (minor).
- `Placement::alongside` was removed. Its callers were checked by text search (`Placement::` in crates/): implement, aggregate, address and write use `Placement::focused()`, and review uses `focused()`/`split_off()`. The build confirms that no caller was left behind.
- Text search for stale names in crates/, README.md and settings/: `runtime.toml`, `opencode`, unprefixed skill and reference names, and "three". The only hits left are intentional: references to mature-plan, the opencode rejection tests, and "reads three tables", which is still true.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read (in full)
- aug-PLAN.md: read
- .claude/references/review-contract.md: read

EVIDENCE:
- Cargo.toml, Cargo.lock and every crates/*/Cargo.toml are identical to mature-plan d4f5797 (`git diff --no-index --stat` shows no entry for them).
- The crate differences from mature-plan come to 30 files, +974/-115. Each is in the ledger.
- crates/common/src/passes.rs:6-21 holds `LENSES: [&str; 8]`, and crates/review/src/lens.rs uses `common::passes::LENSES`.
- crates/common/src/runtime.rs:14 has `FILE_NAME = "mdbook-runtime.toml"`. The six `RUNTIME_TOML_FILE_PATH = "./mdbook-runtime.toml"` are at address/main.rs:18, aggregate/main.rs:17, implement/main.rs:17, review/main.rs:24, worktree/main.rs:20 and write/main.rs:20.
- settings/claude/config.toml: copy_from_after_delete lists 22 entries, delete lists four `.claude` paths, and both `commands = []`.
- `git submodule status` shows both submodules at their pinned commits, and both submodule working trees are clean.

VALIDATION_RUN:
- `git status --porcelain` at start and before writing this report: identical output both times.
- `cargo build` -> exit 0
- `cargo clippy` -> exit 0
- `cargo clippy --all-targets` -> exit 0
- `cargo test` -> exit 0
- `cargo fmt --check` -> exit 0
- No result I got disagrees with anything the diff claims. README.md says "`cargo test` checks that the config names it, along with every lens's agent and review skill, and that each file it names exists", and the provisioning tests do exactly that and pass.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- none

MINOR_OPTIONAL_IGNORED:
- 7 minor:
  - PLAN.md has stray hard line breaks ("Keep" / "§1 Confirm" at :341-342; "is" / "the" / "silent failure" at :523-525) and one over-long line at :329.
  - herdr's `Placement` moved out of lib.rs into its own file, alongside the new direction.rs and split.rs. mature-plan keeps it in lib.rs.
  - The new review error constructors are `pub(crate)` and their messages are lower-case, where the existing ones are `pub` and capitalised.
  - The common crate's unit tests read the binaries' main.rs files as text and keep their own `BINARIES` list.
  - The commented config.toml examples `--agent mdbook-aggregate-review` / `mdbook-address-findings` name agents that don't exist. This was already so in mature-plan, under the old names.
  - README.md's "Three behaviours worth knowing, the same in both" is carried over from mature-plan.
  - Two behaviours have no unit test: the `Direction::as_str` mapping and the `--ratio` argument in `herdr::start_agent`. PLAN.md step 12 defines the required tests and assigns confirming herdr panes to a real run ("Not part of done"), so this is not material under the authority order.

NOT_VERIFIED:
- Steps 4-9 are not in the diff. PLAN.md steps 4-9 call for .claude/references/mdbook-review-contract.md, .claude/references/mdbook-plan-operation-format.md, eight .claude/agents/audit-<lens>.md, eight .claude/skills/review-<lens>/SKILL.md, and .claude/skills/mdbook-{implement-plan,aggregate-review,address-findings,write-plan}/SKILL.md. None of them appears in the diff, presumably because the run's `exclude = [".claude"]` filters them out. Their contents could not be reviewed against the plan or AGENTS.md. Per the contract, I did not go looking for them. The only evidence about them is that the provisioning tests pass, which confirms that the agent and review-skill files exist in this worktree and nothing more.
- Who edited PLAN.md is unknown. PLAN.md is modified relative to the baseline commit (the "Naming" section and the renamed paths throughout). aug-PLAN.md:9-16 records the renames as a user-confirmed decision that replaces an earlier version of the plan, so I have treated the edited text as the plan. I could not verify from the tree whether the user or the implementer made the edit.
- I did not run the herdr grid layout against a live herdr server. PLAN.md step 12 assigns that to the user's real run.

ZERO_CHANGES_REQUIRED:
- unclear (nothing blocking or material in the diff as handed over, but plan steps 4-9 are absent from it and could not be reviewed)
