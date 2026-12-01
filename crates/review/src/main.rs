mod config;
mod diff;
mod error;
mod grid;
mod lens;
mod pass;
mod session;

#[cfg(test)]
mod tests;

// ---------------------------------------------------------------------------------------------- //

use crate::{
    config::{Config, Overrides},
    error::ReviewError,
};

// ---------------------------------------------------------------------------------------------- //

use clap::Parser;
use std::{path::Path, process::ExitCode};

const RUNTIME_TOML_FILE_PATH: &str = "./mdbook-runtime.toml";
const DIFF_FILE_NAME: &str = "diff.patch";

/// Review a worktree's implementation, one fresh reviewer per audit lens.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// Close the review workspace instead of starting one. Takes its panes with
    /// it. The reports on disk are untouched.
    #[arg(long)]
    close: bool,

    /// Values that win over the ones in the config file.
    #[command(flatten)]
    overrides: Overrides,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            common::error::report(&error);
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), ReviewError> {
    let args = Args::parse();

    let config_path = common::runtime::config_path(Path::new(RUNTIME_TOML_FILE_PATH))?;

    let mut config = Config::load(&config_path)?;
    config.apply(args.overrides);

    // Closing needs the label and nothing else. Deliberately before the checks
    // below: a worktree already deleted is exactly when a leftover workspace is
    // still sitting in the sidebar, and refusing to tidy up then would be
    // backwards.
    if args.close {
        return close_workspaces(&config);
    }

    let worktree = config
        .working_directory()
        .canonicalize()
        .map_err(|error| ReviewError::directory_not_found(config.working_directory(), error))?;

    // Reviewing the live repository would be reviewing work that cannot be
    // thrown away, which is the one assumption everything here rests on.
    if !diff::is_linked_worktree(&worktree)? {
        return Err(ReviewError::not_a_worktree(&worktree));
    }

    let lenses = lens::chosen(config.lens.as_deref())?;

    // Setup runs before anything is written or started.
    //
    // Before the diff, so the snapshot and the tree the reviewers inspect are
    // the same state: reindexing afterwards would leave them describing a tree
    // that no longer matches. Before the pass directory, so a failed setup
    // leaves no half-finished pass behind.
    if !config.commands.is_empty() {
        eprintln!("preparing {}", worktree.display());
        common::run::commands(&worktree, &config.commands)?;
    }

    // The root holds every pass; this run writes into a numbered one beneath it.
    // The diff excludes the whole root, so no pass ever reviews another's reports.
    let root = config.reports_directory(&worktree);
    let pass = pass::next(&root)?;

    let baseline = diff::capture(
        &worktree,
        &pass.directory.join(DIFF_FILE_NAME),
        &root,
        &config.exclude,
    )?;

    eprintln!("config {}", config_path.display());
    eprintln!("reviewing {}", worktree.display());
    eprintln!("baseline {} ({})", baseline.tree, baseline.commit);
    eprintln!("fingerprint {}", baseline.fingerprint);
    eprintln!("pass {} at {}", pass.index, pass.directory.display());

    let placed = session::start(&config, &worktree, &baseline, &pass.directory, &lenses)?;

    println!("herdr workspace {}", placed.workspace_id);

    for started in &placed.started {
        println!(
            "  {} -> {}/{}.md ({})",
            started.lens,
            pass.directory.display(),
            started.lens,
            started.terminal_id
        );
    }

    Ok(())
}

/// Close every herdr workspace this config would have opened.
///
/// Matched by label rather than by id, because the id was printed once at the
/// start of a run nobody kept. More than one can match after several runs, and
/// closing all of them is the point: the reports are on disk and the panes have
/// nothing left to say.
fn close_workspaces(config: &Config) -> Result<(), ReviewError> {
    let label = config.workspace_label(config.working_directory());

    let matching: Vec<_> = herdr::workspaces()?
        .into_iter()
        .filter(|workspace| workspace.label == label)
        .collect();

    if matching.is_empty() {
        println!("no workspace named {label}");
        return Ok(());
    }

    for workspace in &matching {
        herdr::close_workspace(&workspace.id)?;
        println!("closed {} ({})", workspace.label, workspace.id);
    }

    Ok(())
}
