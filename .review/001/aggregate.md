PASS:
- 001

BLOCKING:
none

MATERIAL:
1. PLAN.md:27-45, :130-133 — The "Naming" section reverses the baseline's "Assumed without asking" decision to keep `runtime.toml` and the four skill names, and steps 1, 3 and 5-12 follow it. The user has confirmed they approved this rename, but nothing in the tree records that, and there is no aug-PLAN.md. Record the approved naming in aug-PLAN.md.
   breaks: without a record, every later pass sees the plan rewritten with no recorded agreement and raises it again, and `write` carries the decision into the live repository's PLAN.md with nothing showing it was approved.

2. PLAN.md:44-45 — The sentence states the wrong rule for when a name needs the `mdbook-` prefix. Its test, "none of them matches a path of mature-plan's", is false: `settings/claude/config.toml`, the prompts and every `crates/<name>/...` path exist at the same paths in mature-plan. The rule that actually decides it, that mature-plan reads only `runtime.toml` and `.claude/` from the worktree (PLAN.md:29), is not the one the sentence gives.
   breaks: anyone applying the stated test to a new file gets the wrong answer for `settings/` and `crates/`, and may misjudge a future file under `.claude/` or at the root; the false statement also travels with the plan to the live repository.

3. crates/common/src/runtime.rs:14, :76-110 — No test covers the step 1 runtime changes: `FILE_NAME = "mdbook-runtime.toml"`, the six duplicated `RUNTIME_TOML_FILE_PATH` literals in each binary's main.rs, the shipped mdbook-runtime.toml resolving to settings/claude/config.toml, or the rejection of `active = "opencode"`.
   breaks: if these drift apart, or `FILE_NAME` reverts to `runtime.toml` (reintroducing the collision with mature-plan), every affected binary fails at startup or `[worktree]` silently falls back to the general config, while `cargo test`, the done gate, stays green.

NEEDS_DECISION:
none

UNRESOLVED_COUNT:
- 3
