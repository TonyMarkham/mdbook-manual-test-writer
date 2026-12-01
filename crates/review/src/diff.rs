use crate::error::{ReviewError as Error, ReviewResult as Result};

use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// The baseline a review measures against, and the diff from it.
#[derive(Debug)]
pub struct Baseline {
    /// Commit the worktree was checked out at.
    pub commit: String,

    /// Tree object of that commit, which is the stable name for the baseline.
    pub tree: String,

    /// Object id of the diff itself, naming the proposed state.
    ///
    /// The baseline tree cannot do this job. Nothing here ever commits, so
    /// `HEAD` never moves and its tree id is the same on every pass however much
    /// the working tree changed in between. The diff is what differs, so hashing
    /// it gives two passes something they can actually be compared on.
    pub fingerprint: String,

    /// File the complete diff was written to.
    pub diff_path: PathBuf,
}

/// Write the complete diff from the worktree's checked-out commit to its
/// current state, and say what it was measured against.
///
/// Implementation happens in the working tree without commits, so the baseline
/// is simply `HEAD`: nothing has moved it. Untracked files are diffed one by one
/// against nothing, because a plain `git diff` would not mention them at all and
/// a new file is exactly the kind of change a review must see.
/// `reports` and everything in `exclude` are left out. Reviews live in the tree,
/// so a second pass would otherwise review the first pass's reports; and a
/// worktree carries scaffolding that was never part of the work under review.
///
/// Exclusions cover deletions as well as additions, which is why this is done
/// here rather than with a `.gitignore` in the worktree. An ignore rule only
/// governs untracked files: delete something git already tracks and the deletion
/// stays in the diff however it is ignored.
pub fn capture(
    worktree: &Path,
    into: &Path,
    reports: &Path,
    exclude: &[PathBuf],
) -> Result<Baseline> {
    let commit = git(worktree, &["rev-parse", "HEAD"])?;
    let tree = git(worktree, &["rev-parse", "HEAD^{tree}"])?;

    // The reports root is always excluded; the config adds to it.
    let mut skipped: Vec<PathBuf> = reports
        .strip_prefix(worktree)
        .ok()
        .map(Path::to_path_buf)
        .into_iter()
        .collect();

    skipped.extend(exclude.iter().cloned());

    let pathspecs: Vec<String> = skipped
        .iter()
        .map(|path| format!(":(exclude,glob){}/**", path.display()))
        .chain(
            skipped
                .iter()
                .map(|path| format!(":(exclude){}", path.display())),
        )
        .collect();

    let mut arguments = vec!["diff", "--patch", "--stat", "HEAD"];

    if !pathspecs.is_empty() {
        arguments.push("--");
        arguments.extend(pathspecs.iter().map(String::as_str));
    }

    let mut diff = git(worktree, &arguments)?;

    let untracked = git(worktree, &["ls-files", "--others", "--exclude-standard"])?;

    for file in untracked.lines().filter(|line| !line.trim().is_empty()) {
        if skipped
            .iter()
            .any(|prefix| Path::new(file).starts_with(prefix))
        {
            continue;
        }

        // `--no-index` against /dev/null renders a new file as an addition
        // without touching the index, which a reviewer must stay out of anyway.
        // It exits 1 when the two sides differ, which here is always.
        let addition =
            git_allowing_differences(worktree, &["diff", "--no-index", "/dev/null", file])?;

        diff.push('\n');
        diff.push_str(&addition);
    }

    if diff.trim().is_empty() {
        return Err(Error::nothing_to_review(worktree, &commit));
    }

    if let Some(parent) = into.parent() {
        std::fs::create_dir_all(parent).map_err(|error| Error::diff_write(parent, error))?;
    }

    // Hashed before the header goes on, so the value does not depend on itself.
    let fingerprint = fingerprint(worktree, &diff)?;

    let header = format!(
        "# Complete diff for review\n\
         #\n\
         # baseline commit: {commit}\n\
         # baseline tree:   {tree}\n\
         # diff fingerprint: {fingerprint}\n\
         # worktree:        {}\n\
         #\n\
         # Everything below is the cumulative change from that baseline to the\n\
         # worktree's current state, including untracked files.\n\
         #\n\
         # The fingerprint names this proposed state. The baseline tree cannot:\n\
         # nothing here commits, so HEAD never moves and its tree is identical on\n\
         # every pass. Two passes sharing a fingerprint reviewed the same tree.\n\n",
        worktree.display()
    );

    std::fs::write(into, header + &diff).map_err(|error| Error::diff_write(into, error))?;

    Ok(Baseline {
        commit,
        tree,
        fingerprint,
        diff_path: into.to_path_buf(),
    })
}

/// Git's object id for the diff's contents.
///
/// `git hash-object` rather than a hash of our own: it is already here, it is
/// stable across versions and machines, and the value means something a person
/// can check with the same command.
fn fingerprint(worktree: &Path, diff: &str) -> Result<String> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(worktree)
        .arg("hash-object")
        .arg("--stdin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = command
        .spawn()
        .map_err(|error| Error::not_runnable(describe(&command), error))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(diff.as_bytes())
            .map_err(|error| Error::not_runnable(describe(&command), error))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|error| Error::not_runnable(describe(&command), error))?;

    if !output.status.success() {
        return Err(Error::failed(
            describe(&command),
            first_line(&output.stderr),
            output.status,
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Confirm the path really is a linked worktree, not the repository itself.
///
/// Reviewing the live repository would be reviewing work that is not disposable,
/// and the whole arrangement assumes the tree under review can be thrown away.
pub fn is_linked_worktree(path: &Path) -> Result<bool> {
    let common = git(path, &["rev-parse", "--git-common-dir"])?;
    let own = git(path, &["rev-parse", "--git-dir"])?;

    Ok(common != own)
}

fn git(worktree: &Path, arguments: &[&str]) -> Result<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(worktree).args(arguments);

    let output = command
        .output()
        .map_err(|error| Error::not_runnable(describe(&command), error))?;

    if !output.status.success() {
        return Err(Error::failed(
            describe(&command),
            first_line(&output.stderr),
            output.status,
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_owned())
}

/// The same, for commands whose exit code reports "these differ" rather than a
/// failure. Only a code above 1 is a real problem.
fn git_allowing_differences(worktree: &Path, arguments: &[&str]) -> Result<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(worktree).args(arguments);

    let output = command
        .output()
        .map_err(|error| Error::not_runnable(describe(&command), error))?;

    if output.status.code().is_none_or(|code| code > 1) {
        return Err(Error::failed(
            describe(&command),
            first_line(&output.stderr),
            output.status,
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_owned())
}

fn first_line(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("no explanation given")
        .to_owned()
}

fn describe(command: &Command) -> String {
    let mut rendered = command.get_program().to_string_lossy().into_owned();

    for argument in command.get_args() {
        rendered.push(' ');
        rendered.push_str(&argument.to_string_lossy());
    }

    rendered
}
