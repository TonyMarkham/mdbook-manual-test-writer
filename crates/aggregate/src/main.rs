mod config;
mod error;
mod session;

// ---------------------------------------------------------------------------------------------- //

use crate::{
    config::{AGGREGATE_FILE_NAME, Config, Overrides},
    error::AggregateError,
};

// ---------------------------------------------------------------------------------------------- //

use clap::Parser;
use std::{path::Path, process::ExitCode};

const RUNTIME_TOML_FILE_PATH: &str = "./mdbook-runtime.toml";
const DIFF_FILE_NAME: &str = "diff.patch";

/// Consolidate a review pass into one document for the implementer.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// Close the aggregator's workspace instead of starting one. Takes its panes
    /// with it.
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

fn run() -> Result<(), AggregateError> {
    let args = Args::parse();

    let config_path = common::runtime::config_path(Path::new(RUNTIME_TOML_FILE_PATH))?;

    let mut config = Config::load(&config_path)?;
    config.apply(args.overrides);

    // Closing needs the label and nothing else.
    if args.close {
        return close_workspaces(&config);
    }

    let worktree = config
        .working_directory()
        .canonicalize()
        .map_err(|error| AggregateError::directory_not_found(config.working_directory(), error))?;

    let root = config.reports_directory(&worktree);
    let passes =
        common::passes::passes(&root).map_err(|error| AggregateError::unreadable(&root, error))?;

    if passes.is_empty() {
        return Err(AggregateError::no_passes(&root));
    }

    // Named pass, or the most recent one. The most recent is what usually wants
    // aggregating; naming one is for going back over a pass already done.
    let position = match config.pass {
        Some(index) => passes
            .iter()
            .position(|pass| pass.index == index)
            .ok_or_else(|| AggregateError::no_passes(&root))?,
        None => passes.len() - 1,
    };

    let current = &passes[position];

    if current.reports.is_empty() {
        return Err(AggregateError::pass_empty(
            current.index,
            &current.directory,
        ));
    }

    // A pass with a lens still running would be consolidated as though that lens
    // had nothing to say, and the resulting document would look complete.
    if !current.finished() && !config.allow_unfinished {
        return Err(AggregateError::pass_unfinished(
            current.index,
            current.missing.len(),
            common::passes::LENSES.len(),
        ));
    }

    // Only passes before this one are history. A later pass reviewed a different
    // tree, and showing it here would be handing the aggregator the future.
    let earlier: Vec<_> = passes[..position].iter().collect();

    let output = current.directory.join(AGGREGATE_FILE_NAME);
    let diff = current.directory.join(DIFF_FILE_NAME);
    let diff = diff.is_file().then_some(diff);

    eprintln!("config {}", config_path.display());
    eprintln!(
        "aggregating pass {:03} ({} report(s), {} earlier pass(es))",
        current.index,
        current.reports.len(),
        earlier.len()
    );

    if !current.finished() {
        eprintln!("warning: missing {}", current.missing.join(", "));
    }

    let placed = session::start(
        &config,
        &worktree,
        current,
        &earlier,
        &output,
        diff.as_deref(),
    )?;

    println!("herdr workspace {}", placed.workspace_id);
    println!("  {} ({})", output.display(), placed.terminal_id);

    Ok(())
}

/// Close every herdr workspace this config would have opened.
fn close_workspaces(config: &Config) -> Result<(), AggregateError> {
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
