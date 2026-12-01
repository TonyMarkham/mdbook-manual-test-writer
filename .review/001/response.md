PASS:
- 001

FINDINGS_ANSWERED:
- 3 of 3

REFERENCE_DOCS:
- AGENTS.md — read in full
- PLAN.md (the plan) — read in full

ACCEPTED:
- MATERIAL 1 — PLAN.md:27-45, :130-133: the "Naming" section reverses the baseline's "Assumed without asking" decision to keep `runtime.toml` and the four skill names; the user approved it, but nothing in the tree records that and there is no aug-PLAN.md. Record the approved naming in aug-PLAN.md.
  evidence: `git diff HEAD -- PLAN.md` shows the committed PLAN.md (0c18a2c) said "the six binaries keep their names, and so do the skills `implement-plan`, `aggregate-review`, `address-findings` and `write-plan`. Their contents change; their names and slash commands don't.", and the working tree replaces that with "Naming" (PLAN.md:27-45) and the narrowed assumption at PLAN.md:130-133. No `aug-PLAN.md` existed at the worktree root. The working-tree "Naming" section does not say the renames were confirmed; PLAN.md:88 "The user has confirmed all four." covers decisions 1-4 only.
  fix: created `aug-PLAN.md` (the plan stays unedited) with an entry for PLAN.md:27-45 and :130-133 stating that the `mdbook-` renames in "Naming" are a confirmed decision, not an assumption, that they replace the earlier version's assumption that `runtime.toml` and the four skills keep mature-plan's names, and that only the six binaries keeping their names remains an assumption. The entry names no review, pass or finding.

- MATERIAL 2 — PLAN.md:44-45: "none of them matches a path of mature-plan's" is false for `settings/claude/config.toml`, the prompts and every `crates/<name>/...`; the deciding rule is that mature-plan reads only `runtime.toml` and `.claude/` from the worktree.
  evidence: `submodules/mature-plan` (d4f5797) has `settings/claude/config.toml`, `settings/claude/prompts/` and `crates/{address,aggregate,common,herdr,implement,review,worktree,write}/`, the same paths this repository uses, so the sentence's stated reason is false. What mature-plan reads from a worktree that this repository could supply is `<worktree>/runtime.toml` (`mp:crates/common/src/runtime.rs:123-145`, `config_path`), a config only through that file (`active_config`, relative to the runtime file), and `.claude/` through its sessions. Its lens skills and agents are the three under `mp:.claude/skills/review-*` and `mp:.claude/agents/audit-*` (`code-api-error-and-data-flow`, `repo-directives-and-architecture`, `verification-operations-security-and-order`); none of this repository's eight lens names is one of them. The plan is never edited, so the correction is an augmentation entry.
  fix: added a second entry to `aug-PLAN.md` for PLAN.md:44-45. It says the crates and `settings/claude/` do share mature-plan's paths, and keep their names because mature-plan never reads them from a worktree: of this repository's files it reads `runtime.toml` there (`config_path`), a config only through the path that file names, and `.claude/` through its sessions. The rule it states: a path takes the `mdbook-` prefix when it is `runtime.toml`, or is under `.claude/` and matches one of mature-plan's paths there. It also says why the eight lens skills and agents need no prefix, naming mature-plan's three lenses.

- MATERIAL 3 — crates/common/src/runtime.rs:14, :76-110: no test covers `FILE_NAME = "mdbook-runtime.toml"`, the six `RUNTIME_TOML_FILE_PATH` literals, the shipped mdbook-runtime.toml resolving to settings/claude/config.toml, or rejection of `active = "opencode"`.
  evidence: the only test files in the workspace are `crates/common/src/tests/{lenses,provisioning}.rs` and `crates/review/src/tests/*`; none references `runtime`, `FILE_NAME`, `RUNTIME_TOML_FILE_PATH` or `mdbook-runtime.toml`. The six literals are at `crates/{address,aggregate,implement,review,worktree,write}/src/main.rs` (`const RUNTIME_TOML_FILE_PATH: &str = "./mdbook-runtime.toml";`), each independent of `common::runtime::FILE_NAME`, which `config_path` (`crates/common/src/runtime.rs:133`) uses for the worktree copy. A revert of either side keeps `cargo test` exit 0 today.
  fix: added `crates/common/src/tests/runtime.rs`, registered in `crates/common/src/tests/mod.rs` (module doc comment updated to name it). Five tests, each returning `Result`: (1) `<root>/<FILE_NAME>` is a file; (2) `active_config` on the shipped runtime file resolves to `<root>/settings/claude/config.toml`, which is a file; (3) each of the six binaries' `main.rs` declares `RUNTIME_TOML_FILE_PATH` with a literal whose file name is `FILE_NAME` (read from source, and an error if the declaration cannot be found); (4) `active = "opencode"` with an `[opencode]` table is `Error::Parse`; (5) `active = "opencode"` with no table is `Error::NoProfile` for `opencode`. Tests 4-5 write the runtime file to a per-process directory under the system temp dir and remove it. Chose tests over replacing the six literals with `common::runtime::FILE_NAME`, because the finding is about coverage and PLAN.md step 1 keeps the six constants. Regression check run: changing `crates/write/src/main.rs`'s literal to `./runtime.toml` failed test 3; changing `FILE_NAME` to `runtime.toml` failed tests 1-3. Both files were restored from copies and compared byte-identical with `cmp`.

DISPUTED:
- none

PARTIALLY_ACCEPTED:
- none

FILES_CHANGED:
- aug-PLAN.md (new)
- crates/common/src/tests/runtime.rs (new)
- crates/common/src/tests/mod.rs

VALIDATION:
- `cargo fmt --check` — exit 1 on the first run (my new `runtime.rs` test file: one `const` line over width); corrected by hand, then exit 0
- `cargo build` — exit 0
- `cargo clippy` — exit 0
- `cargo clippy --all-targets` — exit 0
- `cargo test` — exit 0
- `cargo test -p common runtime` with `crates/write/src/main.rs` temporarily set to `./runtime.toml` — exit status not captured (output was piped through grep); output showed test 3 FAILED and `test result: FAILED`, as intended; file restored
- `cargo test -p common runtime` with `FILE_NAME` temporarily set to `runtime.toml` — exit status not captured (output was piped through grep); output showed tests 1-3 FAILED and `test result: FAILED`, as intended; file restored
- final run after restoring: `cargo fmt --check` 0, `cargo build` 0, `cargo clippy` 0, `cargo clippy --all-targets` 0, `cargo test` 0

NOTICED:
- none

BLOCKED:
- none
