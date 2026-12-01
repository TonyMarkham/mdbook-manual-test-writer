# Augmentation — PLAN.md

Corrections to PLAN.md. Where this contradicts the plan, this is correct.

## PLAN.md:27-45 and :130-133 — the `mdbook-` names are a confirmed decision
plan says: "So anything here whose path would match one of mature-plan's gets an `mdbook-` prefix"
           (":27-45", "Naming"), and "Assumed without asking, because it is the smaller change: the six
           binaries keep their names." (":130")
correct:   The renames in "Naming" are a decision the user has confirmed, as decisions 1-4 are, not an
           assumption. `mdbook-runtime.toml`, the skills `mdbook-implement-plan`,
           `mdbook-aggregate-review`, `mdbook-address-findings` and `mdbook-write-plan` with their
           `/mdbook-` slash commands, and the references `mdbook-review-contract.md` and
           `mdbook-plan-operation-format.md` replace an earlier version of this plan, which assumed
           that `runtime.toml` and the skills `implement-plan`, `aggregate-review`,
           `address-findings` and `write-plan` keep mature-plan's names. Only the six binaries keeping
           their names is still an assumption.

## PLAN.md:44-45 — why the other names keep theirs
plan says: "The crate and binary names, `settings/`, and the eight lens skills and agents keep their
           names: none of them matches a path of mature-plan's."
correct:   The crates and `settings/claude/` do sit at the same paths as mature-plan's
           (`crates/<name>/`, `settings/claude/config.toml`, `settings/claude/prompts/`). They keep
           their names because mature-plan never reads them from a worktree. Of this repository's
           files, mature-plan reads `runtime.toml` from a worktree (`mp:crates/common/src/runtime.rs:123-145`,
           `config_path`), a config only through the path that file names, and, through its
           sessions, what is under `.claude/`. So a path takes the `mdbook-` prefix when it is
           `runtime.toml`, or is under `.claude/` and matches one of mature-plan's paths there. The
           eight lens skills and agents are under `.claude/`, but none of their names is one of
           mature-plan's three lenses (`repo-directives-and-architecture`,
           `code-api-error-and-data-flow`, `verification-operations-security-and-order`).
