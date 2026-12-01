use crate::{
    config::Config,
    copy, delete,
    error::{WorktreeError as Error, WorktreeResult as Result},
};

use common::run;

use std::{path::Path, process::Command};

/// Create the git worktree described by `config`.
pub fn create(config: &Config) -> Result<()> {
    let source = config
        .source
        .canonicalize()
        .map_err(|error| Error::source_not_found(&config.source, error))?;

    if !is_git_repo(&source)? {
        return Err(Error::not_a_git_repository(&source));
    }

    if config.destination.exists() {
        return Err(Error::destination_exists(&config.destination));
    }

    // Drop registrations for worktrees whose folders are gone, so a destination
    // wiped from under git (a /tmp clean-out, say) does not block this run.
    // Worktrees still present on disk are untouched.
    prune(&source)?;

    // Builds: git -C <source> worktree add (-b <branch>|--detach) <destination> [start_point]
    //
    //   -C <source>       run git as if it started in the source repo, so we
    //                     don't have to change this process's directory
    //   worktree add      create a new working tree linked to that repo
    //   -b <branch>       only when the config asks for a branch; creates it
    //                     and checks it out in the new worktree
    //   --detach          otherwise; a worktree on a detached HEAD, leaving no
    //                     branch behind in the repo
    //   <destination>     folder to create the worktree in
    //   [start_point]     optional commit-ish to start from; git uses the
    //                     repo's current HEAD when it is omitted
    let mut command = Command::new("git");
    command.arg("-C").arg(&source).arg("worktree").arg("add");

    match &config.branch {
        Some(branch) => {
            command.arg("-b").arg(branch);
        }
        None => {
            command.arg("--detach");
        }
    }

    command.arg(&config.destination);

    if let Some(start_point) = &config.start_point {
        command.arg(start_point);
    }

    let status = command
        .status()
        .map_err(|error| Error::git_not_runnable(describe(&command), error))?;

    if !status.success() {
        return Err(Error::git_failed(describe(&command), status));
    }

    // Seed the fresh worktree with files git does not track, such as `.env`.
    for copy_from in &config.copy_from {
        copy::entry(&config.copy_base, copy_from, &config.destination)?;
    }

    // Clears out things the copy above brought in as well as files that came
    // from the repo.
    delete::paths(&config.destination, &config.delete)?;

    // A second round of copying, for anything that has to outlive the deletes.
    for copy_from in &config.copy_from_after_delete {
        copy::entry(&config.copy_after_base, copy_from, &config.destination)?;
    }

    // And for files that have to land somewhere other than under their own name.
    for entry in &config.copy_to {
        copy::named(&entry.from, &config.destination, &entry.to)?;
    }

    // Only now, with the worktree fully assembled, is it worth running these.
    // Any failure above returned early and never reached this line.
    run::commands(&config.destination, &config.commands)?;

    Ok(())
}

/// Remove the worktree at `config.destination` from the repo that owns it.
///
/// This is `git worktree remove`, not a plain delete: git drops its own
/// bookkeeping as well as the directory. Uncommitted work in that worktree is
/// discarded, which is what `--force` buys us; without it git refuses to touch
/// a dirty worktree.
pub fn remove(config: &Config) -> Result<()> {
    let source = config
        .source
        .canonicalize()
        .map_err(|error| Error::source_not_found(&config.source, error))?;

    if !is_git_repo(&source)? {
        return Err(Error::not_a_git_repository(&source));
    }

    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(&source)
        .arg("worktree")
        .arg("remove")
        .arg("--force")
        .arg(&config.destination);

    let status = command
        .status()
        .map_err(|error| Error::git_not_runnable(describe(&command), error))?;

    if !status.success() {
        return Err(Error::git_failed(describe(&command), status));
    }

    Ok(())
}

/// Forget worktrees git still lists whose directories no longer exist.
fn prune(source: &Path) -> Result<()> {
    let mut command = Command::new("git");
    command.arg("-C").arg(source).arg("worktree").arg("prune");

    let status = command
        .status()
        .map_err(|error| Error::git_not_runnable(describe(&command), error))?;

    if !status.success() {
        return Err(Error::git_failed(describe(&command), status));
    }

    Ok(())
}

fn is_git_repo(source: &Path) -> Result<bool> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(source)
        .arg("rev-parse")
        .arg("--git-dir");

    let output = command
        .output()
        .map_err(|error| Error::git_not_runnable(describe(&command), error))?;

    Ok(output.status.success())
}

/// Render a command as a readable command line, for error messages.
fn describe(command: &Command) -> String {
    let mut rendered = command.get_program().to_string_lossy().into_owned();

    for argument in command.get_args() {
        rendered.push(' ');
        rendered.push_str(&argument.to_string_lossy());
    }

    rendered
}
