mod config;
mod error;
mod findings;
mod session;

// ---------------------------------------------------------------------------------------------- //

use crate::{
    config::{AGGREGATE_FILE_NAME, Config, Overrides, RESPONSE_FILE_NAME},
    error::AddressError,
};

// ---------------------------------------------------------------------------------------------- //

use clap::Parser;
use std::{path::Path, process::ExitCode};

const RUNTIME_TOML_FILE_PATH: &str = "./mdbook-runtime.toml";
const DIFF_FILE_NAME: &str = "diff.patch";

/// Answer a review pass's findings, with evidence, before correcting anything.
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

fn run() -> Result<(), AddressError> {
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
        .map_err(|error| AddressError::directory_not_found(config.working_directory(), error))?;

    let root = config.reports_directory(&worktree);
    let passes =
        common::passes::passes(&root).map_err(|error| AddressError::unreadable(&root, error))?;

    if passes.is_empty() {
        return Err(AddressError::no_passes(&root));
    }

    let pass = match config.pass {
        Some(index) => passes
            .iter()
            .find(|pass| pass.index == index)
            .ok_or_else(|| AddressError::no_passes(&root))?,
        None => passes
            .last()
            .ok_or_else(|| AddressError::no_passes(&root))?,
    };

    // Findings are answered from the consolidated list, not from each lens's
    // separate report. Without it there is no single thing to respond to, and no place
    // the response can be matched back against.
    let aggregate = pass.directory.join(AGGREGATE_FILE_NAME);

    if !aggregate.is_file() {
        return Err(AddressError::no_aggregate(pass.index, AGGREGATE_FILE_NAME));
    }

    let summary = findings::summarise(&aggregate)?;

    // A clean pass means the loop reached what it was aiming for. Starting a
    // session anyway invites changes nobody asked for, on a tree that was about
    // to be promoted.
    if !summary.has_work() && !config.force {
        return Err(AddressError::nothing_to_answer(
            pass.index,
            &summary.describe(),
        ));
    }

    let response = pass.directory.join(RESPONSE_FILE_NAME);
    let diff = pass.directory.join(DIFF_FILE_NAME);
    let diff = diff.is_file().then_some(diff);

    eprintln!("config {}", config_path.display());
    eprintln!("answering pass {:03} ({})", pass.index, summary.describe());

    let placed = session::start(
        &config,
        &worktree,
        pass,
        &aggregate,
        &response,
        diff.as_deref(),
    )?;

    println!("herdr workspace {}", placed.workspace_id);
    println!("  {} ({})", response.display(), placed.terminal_id);

    Ok(())
}

/// Close every herdr workspace this config would have opened.
fn close_workspaces(config: &Config) -> Result<(), AddressError> {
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
