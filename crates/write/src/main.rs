mod config;
mod error;
mod session;

// ---------------------------------------------------------------------------------------------- //

use crate::{
    config::{Config, Overrides},
    error::WriteError,
};

// ---------------------------------------------------------------------------------------------- //

use clap::Parser;
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

const RUNTIME_TOML_FILE_PATH: &str = "./mdbook-runtime.toml";
const DIFF_FILE_NAME: &str = "diff.patch";

/// Write the settled implementation out as a human-executable plan.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// Close the session's workspace instead of starting one.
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

fn run() -> Result<(), WriteError> {
    let args = Args::parse();

    let config_path = common::runtime::config_path(Path::new(RUNTIME_TOML_FILE_PATH))?;

    let mut config = Config::load(&config_path)?;
    config.apply(args.overrides);

    if args.close {
        return close_workspaces(&config);
    }

    let worktree = config
        .working_directory()
        .canonicalize()
        .map_err(|error| WriteError::directory_not_found(config.working_directory(), error))?;

    // The plan is written into the repository the worktree came from, so that it
    // outlives the worktree. `[worktree].source` already names it.
    let source = match &config.source {
        Some(source) => source.clone(),
        None => source_of(&worktree)?,
    };

    let source = source
        .canonicalize()
        .map_err(|error| WriteError::directory_not_found(&source, error))?;

    let root = config.reports_directory(&worktree);
    let passes =
        common::passes::passes(&root).map_err(|error| WriteError::unreadable(&root, error))?;

    if passes.is_empty() {
        return Err(WriteError::no_passes(&root));
    }

    let pass = match config.pass {
        Some(index) => passes
            .iter()
            .find(|pass| pass.index == index)
            .ok_or_else(|| WriteError::no_passes(&root))?,
        None => passes.last().ok_or_else(|| WriteError::no_passes(&root))?,
    };

    let diff = pass.directory.join(DIFF_FILE_NAME);

    if !diff.is_file() {
        return Err(WriteError::no_diff(pass.index, DIFF_FILE_NAME));
    }

    let output = config.output(&source)?;

    eprintln!("config {}", config_path.display());
    eprintln!("settled tree {}", worktree.display());
    eprintln!("diff {}", diff.display());
    eprintln!("writing {}", output.display());

    let placed = session::start(&config, &worktree, &source, pass.index, &diff, &output)?;

    println!("herdr workspace {}", placed.workspace_id);
    println!("  {} ({})", output.display(), placed.terminal_id);

    Ok(())
}

/// The repository a linked worktree belongs to.
///
/// Its common git directory is `<repo>/.git`, so the repository is that path's
/// parent. Read rather than configured, because `[worktree].source` already said it
/// once and two places to state the same thing is one place to get it wrong.
fn source_of(worktree: &Path) -> Result<PathBuf, WriteError> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(worktree)
        .arg("rev-parse")
        .arg("--path-format=absolute")
        .arg("--git-common-dir")
        .output()
        .map_err(|error| WriteError::unreadable(worktree, error))?;

    let common = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim().to_owned());

    common
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| WriteError::no_passes(worktree))
}

/// Close every herdr workspace this config would have opened.
fn close_workspaces(config: &Config) -> Result<(), WriteError> {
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
