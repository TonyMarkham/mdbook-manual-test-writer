use crate::copy::named;

use std::{
    fs,
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};

/// A fresh, empty folder under the system temp directory, unique to this call.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Result<Self, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos();

        let path = std::env::temp_dir().join(format!(
            "worktree-copy-test-{name}-{}-{nanos}",
            process::id()
        ));

        fs::create_dir_all(&path).map_err(|error| format!("{}: {error}", path.display()))?;

        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }

    fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

#[test]
fn given_a_folder_when_copying_it_to_a_named_path_then_its_whole_tree_lands_there_and_merges()
-> Result<(), String> {
    let source = Scratch::new("source")?;
    let worktree = Scratch::new("worktree")?;

    write(&source.path().join("mdbook-base/SKILL.md"), "base")?;
    write(&source.path().join("mdbook-base/assets/book.toml"), "toml")?;

    // Already in the worktree, as copy_from_after_delete leaves it.
    write(
        &worktree.path().join(".claude/skills/review-machine-safety/SKILL.md"),
        "review",
    )?;

    named(source.path(), worktree.path(), Path::new(".claude/skills"))
        .map_err(|error| error.to_string())?;

    let skills = worktree.path().join(".claude/skills");

    if read(&skills.join("mdbook-base/SKILL.md"))? != "base" {
        return Err("mdbook-base/SKILL.md was not copied".to_owned());
    }

    if read(&skills.join("mdbook-base/assets/book.toml"))? != "toml" {
        return Err("mdbook-base/assets/book.toml was not copied".to_owned());
    }

    if read(&skills.join("review-machine-safety/SKILL.md"))? != "review" {
        return Err("what was already in the worktree did not survive".to_owned());
    }

    Ok(())
}

#[test]
fn given_a_file_when_copying_it_to_a_named_path_then_it_lands_under_that_name()
-> Result<(), String> {
    let source = Scratch::new("file-source")?;
    let worktree = Scratch::new("file-worktree")?;

    let from = source.path().join("worktree-settings.json");
    write(&from, "{}")?;

    named(&from, worktree.path(), Path::new(".claude/settings.json"))
        .map_err(|error| error.to_string())?;

    if read(&worktree.path().join(".claude/settings.json"))? != "{}" {
        return Err(".claude/settings.json was not written".to_owned());
    }

    Ok(())
}

#[test]
fn given_a_missing_source_when_copying_it_to_a_named_path_then_it_is_refused()
-> Result<(), String> {
    let worktree = Scratch::new("missing-worktree")?;
    let from = worktree.path().join("does-not-exist");

    match named(&from, worktree.path(), Path::new("anything")) {
        Err(_) => Ok(()),
        Ok(()) => Err("a missing source was accepted".to_owned()),
    }
}

#[test]
fn given_a_target_outside_the_worktree_when_copying_then_it_is_refused() -> Result<(), String> {
    let source = Scratch::new("escape-source")?;
    let worktree = Scratch::new("escape-worktree")?;

    match named(source.path(), worktree.path(), Path::new("../outside")) {
        Err(_) => Ok(()),
        Ok(()) => Err("a target climbing out of the worktree was accepted".to_owned()),
    }
}
