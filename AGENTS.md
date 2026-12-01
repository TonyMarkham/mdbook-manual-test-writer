# AGENTS.md

Guidance for AI coding agents working in this repository.

**The submodules under `submodules/` are for reference only. NEVER change anything in them.**

## Purpose

Claude does not reliably follow a repository's `AGENTS.md` and mdbook skills when it writes manual testing docs. This repository puts that writing through its own review loop, similar to `mature-plan`'s, which catches more of what it gets wrong but guarantees nothing.

In a throwaway worktree of the target repository, Claude writes the docs from a plan, eight blind reviewers check them against the plan, the target repository's `AGENTS.md` and the mdbook skills, and the findings are answered and corrected until three passes in a row come back clean. The result is a `-mature.md` plan in the target repository, which a person carries out by hand.

`PLAN.md` says how this repository differs from `mature-plan`. Read it in full before changing anything.

## Reference Submodules

- **`submodules/mature-plan`**: the known-good implementation this repository is modelled on. `PLAN.md`'s `mp:` paths are relative to it; `PLAN.md` also names `D:\git\mature-plan`, which is the same repository. Where `PLAN.md`'s line numbers don't match, go by the section it names alongside them, and say so.
- **`submodules/mdbook-llm-tools`**: the mdbook skills a target repository has installed under `.claude/skills/`: `mdbook-manual-tests` and its `reference/conventions.md`, `mdbook-base`, `mdbook-steps`, `mdbook-callouts`, `mdbook-os-shells`, `mdbook-expected`, `mdbook-source` and `mdbook-runbooks`. The review lenses press on these.

NEVER change anything under `submodules/`. No edits, no new or deleted files, no commits inside them, no moving them to another commit, no `git submodule update --remote`. They are here only to read. Where `PLAN.md` says to copy their files and then change them, the change is made to the copies in this repository, never to the submodule. If something in a submodule should change, tell the user. It changes in its own repository, not here.

## Code

The Rust workspace is modelled on `mature-plan`'s. Keep its conventions:

- Declare each dependency once in the root `[workspace.dependencies]`. Crates use `{ workspace = true }` and `[lints] workspace = true`.
- Clippy denies `unwrap_used`, `expect_used` and `panic`, and Rust denies `unused_must_use`. Propagate errors instead.
- Each binary has its own `error/mod.rs`: a `thiserror` `Error` enum whose variants carry an `ErrorLocation` and, where there is one, a `#[source]`. It is exported as `<Crate>Error` and `<Crate>Result`.

Work on this repository is done when `cargo build`, `cargo clippy` and `cargo test` exit 0.

## Checks Inside a Run

A run's checks are not this repository's. Against manual testing docs in a target repository, the only checks are:

- `mdbook build <book> -d <new directory under the system temp dir>`, so the build output stays out of the worktree;
- in a runbook book, `.claude/skills/mdbook-runbooks/bin/runbook check --book <book>`.

The run happens in a detached worktree. Beyond those checks, a role may run any operation that changes neither the computer nor the original repository, such as `git status`, `git diff`, reading files, or querying a code index. Inside the worktree, only `implement` and `address` write. Every other role leaves it as it found it.

No role ever:

- runs `mdbook build` without `-d`, or `mdbook serve`;
- opens the built book or its print page, because mdBook's print page starts printing to a real printer as soon as it opens;
- runs a command from a test page, a setup doc or a teardown doc, or any other command that changes the machine.

`PLAN.md` step 3 says where each rule lives.

## Memory

NEVER use Claude Code's memory system. Don't read it, write to it or rely on it.

If something is worth remembering, document it in this AGENTS.md file instead.

## Collaboration

This is a collaborative workflow. Don't go off and do whatever you want.

- Get the user's buy-in before acting on anything beyond exactly what they asked for.
- When you add or change a rule, fixing everything in the repository that breaks it is part of the same request. Do it without asking.
- Hide NOTHING. Be open about what you're doing, what you found, what you changed and what went wrong.

## Quality Over Speed

Quality matters infinitely more than speed.

- Don't claim something is done just to look fast.
- Check every result for quality before presenting it. Ask whether it would pass a rigorous review by another Opus instance, and if it wouldn't, it isn't done.
- Never state a guess as fact. Check it first, and if you can't, say it's unverified.
- Say exactly what is true: no more, no less. Don't claim more than the sources support, and don't fix an overclaim by deleting it. Write the qualified version that is true.
- When a request could mean two things, ask which one rather than picking.
- Finish the whole job. A change isn't done until everything it implies is done too: an ignore rule also takes already-staged or tracked files under it out of the index, a new file is ignored or not on purpose. Never hand the remaining half back to the user as a question.
- Before proposing a commit, check what it would contain with `git status`. A repository with no `.gitignore`, or one that lets build output, IDE files, personal settings or tool state through, is not ready to commit.

## When You're Challenged

You are not infallible. A challenge to your work, whether from the user, a reviewer or a hook, means your work might be wrong.

- Check your work against the challenge before you defend it.
- Never dismiss a challenge as mistaken or malformed until you've checked what it points at.
- If the challenge is right, say so plainly and fix what it found.

## Replies

The user does not read walls of text.

- Keep replies short.
- NEVER pad replies. Answer only what was asked: no explanations, justifications, history, excuses or offers the user didn't ask for.
- Put anything that needs the user's decision or action first, not buried in a report.

## Asking Questions

NEVER use Claude Code's question interface (multiple-choice prompts or answer buttons). When you need input, ask in plain chat and have a real conversation.

NEVER end a reply with a question on its own last line. The Claude desktop app turns that into answer buttons. Put the question first, with other text after it.

## Answering Questions

When the user asks a question, answer it. A question is NEVER a request for edits or any other action. Don't change anything until the user explicitly asks for a change.
