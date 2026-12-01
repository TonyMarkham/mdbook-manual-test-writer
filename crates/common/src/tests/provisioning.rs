use crate::passes::LENSES;

use std::{collections::HashSet, path::PathBuf};

/// This repository's root, relative to the `common` crate's manifest directory.
const REPOSITORY_ROOT: &str = "../..";

/// The shipped config, relative to the repository root.
const CONFIG_FILE: &str = "settings/claude/config.toml";

/// The folder the config's relative entries are measured from, relative to the
/// repository root.
const CONFIG_DIRECTORY: &str = "settings/claude";

/// The config's table and list naming what is copied into a worktree after the
/// deletes.
const WORKTREE_TABLE: &str = "worktree";
const COPY_AFTER_DELETE: &str = "copy_from_after_delete";

/// The review contract's entry in that list. Without it the reviewers start with
/// no rules and no report format, and nothing says so.
const CONTRACT_ENTRY: &str = "../../.claude/references/mdbook-review-contract.md";

/// The repository root, found from `CARGO_MANIFEST_DIR`.
fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(REPOSITORY_ROOT)
}

/// A lens's agent, relative to the repository root.
fn agent(lens: &str) -> String {
    format!(".claude/agents/audit-{lens}.md")
}

/// A lens's review skill, relative to the repository root.
fn review_skill(lens: &str) -> String {
    format!(".claude/skills/review-{lens}/SKILL.md")
}

/// `[worktree].copy_from_after_delete` from the shipped config.
fn copied_after_delete() -> Result<Vec<String>, String> {
    let path = repository_root().join(CONFIG_FILE);

    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;

    let config: toml::Table = toml::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;

    let entries = config
        .get(WORKTREE_TABLE)
        .and_then(|worktree| worktree.get(COPY_AFTER_DELETE))
        .and_then(toml::Value::as_array)
        .ok_or(format!("no [{WORKTREE_TABLE}].{COPY_AFTER_DELETE} array"))?;

    entries
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .map(ToOwned::to_owned)
                .ok_or(format!("{entry} is not a string"))
        })
        .collect()
}

#[test]
fn given_every_lens_when_looking_for_its_agent_and_review_skill_then_both_exist()
-> Result<(), String> {
    // given
    let root = repository_root();

    for lens in LENSES {
        // when
        let missing = [agent(lens), review_skill(lens)]
            .into_iter()
            .find(|file| !root.join(file).is_file());

        // then
        if let Some(file) = missing {
            return Err(format!("`{lens}` has no {file}"));
        }
    }

    Ok(())
}

#[test]
fn given_the_shipped_config_when_reading_what_it_copies_then_it_names_the_contract_and_every_lens()
-> Result<(), String> {
    // given
    let mut wanted = vec![CONTRACT_ENTRY.to_owned()];

    for lens in LENSES {
        wanted.push(format!("{REPOSITORY_ROOT}/{}", agent(lens)));
        wanted.push(format!("{REPOSITORY_ROOT}/{}", review_skill(lens)));
    }

    // when
    let copied: HashSet<String> = copied_after_delete()?.into_iter().collect();

    // then
    match wanted.iter().find(|entry| !copied.contains(*entry)) {
        Some(entry) => Err(format!("{COPY_AFTER_DELETE} does not name {entry}")),
        None => Ok(()),
    }
}

#[test]
fn given_the_shipped_config_when_resolving_what_it_copies_then_every_entry_is_a_file()
-> Result<(), String> {
    // given
    let base = repository_root().join(CONFIG_DIRECTORY);

    // when
    let missing = copied_after_delete()?
        .into_iter()
        .find(|entry| !base.join(entry).is_file());

    // then
    match missing {
        Some(entry) => Err(format!(
            "{COPY_AFTER_DELETE} names {entry}, which is not a file"
        )),
        None => Ok(()),
    }
}
