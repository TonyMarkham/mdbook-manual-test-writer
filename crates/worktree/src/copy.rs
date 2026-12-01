use crate::{
    error::{WorktreeError as Error, WorktreeResult as Result},
    paths::is_contained,
};

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

/// Copy one `copy_from` entry into the worktree at `to`.
///
/// `entry` is the path as written in the config or on the command line, and
/// `base` is what a relative one is measured from (the config file's folder,
/// or the working directory for a command line flag).
///
/// A relative entry that stays inside its base keeps its folders, so
/// `./.claude/settings.json` lands at `<worktree>/.claude/settings.json`. One
/// that climbs out of its base lands where it points once the climbs are
/// done, mirroring what is left: `../../.claude/skills/x` measured from
/// `settings/claude/` has reached the repository root by the time it names
/// `.claude/skills/x`, so that is where it lands. An absolute entry has no
/// relative path to mirror, so it lands at the root under its own name.
/// Either way, existing files are overwritten.
pub fn entry(base: &Path, entry: &Path, to: &Path) -> Result<()> {
    let from = base.join(entry);
    let target = to.join(landing_place(entry, &from)?);

    let metadata =
        fs::symlink_metadata(&from).map_err(|error| Error::copy_source_unreadable(&from, error))?;

    if metadata.is_dir() {
        copy_contents(&from, &target)
    } else {
        copy_file(&from, &target)
    }
}

/// Where an entry ends up inside the worktree, relative to its root.
fn landing_place(entry: &Path, from: &Path) -> Result<PathBuf> {
    // A relative entry that stays put describes its own place in the worktree.
    if is_contained(entry) {
        return Ok(entry.to_path_buf());
    }

    // A relative entry that climbs out describes its place from the folder it
    // climbs to, so drop the climbs and mirror what is left. Only when what is
    // left stays put: anything still climbing has no honest landing spot.
    if entry.is_relative() {
        let remainder: PathBuf = entry
            .components()
            .skip_while(|component| matches!(component, Component::ParentDir))
            .collect();

        if is_contained(&remainder) && !remainder.as_os_str().is_empty() {
            return Ok(remainder);
        }
    }

    // Anything else — absolute, or still climbing after the leading `..` run —
    // has no path worth mirroring, so it lands at the root under its own name.
    from.canonicalize()
        .map_err(|error| Error::copy_source_unreadable(from, error))?
        .file_name()
        .map(PathBuf::from)
        .ok_or_else(|| Error::copy_name_not_derivable(from))
}

/// Copy one file or folder to a path you name inside the worktree.
///
/// Unlike `entry`, neither side is guessed: `from` is read as given and `to` is
/// taken as written, relative to the worktree root. A folder's contents are
/// copied into `to`, merging with whatever is already there. Missing parent
/// directories are created, and existing files are overwritten.
pub fn named(from: &Path, worktree: &Path, to: &Path) -> Result<()> {
    // Writing is destructive, so refuse anything that could reach outside the
    // worktree: absolute paths, and any `..` climbing past the root.
    if !is_contained(to) {
        return Err(Error::copy_target_escapes(to));
    }

    let target = worktree.join(to);

    if from.is_dir() {
        copy_contents(from, &target)
    } else if from.is_file() {
        copy_file(from, &target)
    } else {
        Err(Error::copy_source_unreadable(
            from,
            std::io::Error::new(std::io::ErrorKind::NotFound, "not a file or folder"),
        ))
    }
}

fn copy_file(from: &Path, to: &Path) -> Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|error| Error::copy_failed(from, parent, error))?;
    }

    fs::copy(from, to).map_err(|error| Error::copy_failed(from, to, error))?;

    Ok(())
}

fn copy_contents(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to).map_err(|error| Error::copy_failed(from, to, error))?;

    let entries = fs::read_dir(from).map_err(|error| Error::copy_failed(from, to, error))?;

    for entry in entries {
        let entry = entry.map_err(|error| Error::copy_failed(from, to, error))?;

        let source = entry.path();
        let target = to.join(entry.file_name());

        let file_type = entry
            .file_type()
            .map_err(|error| Error::copy_failed(&source, &target, error))?;

        if file_type.is_dir() {
            copy_contents(&source, &target)?;
        } else {
            fs::copy(&source, &target)
                .map_err(|error| Error::copy_failed(&source, &target, error))?;
        }
    }

    Ok(())
}
