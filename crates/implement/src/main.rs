mod config;
mod error;
mod session;

// ---------------------------------------------------------------------------------------------- //

use crate::{
    config::{Config, Overrides},
    error::ImplementError,
};

// ---------------------------------------------------------------------------------------------- //

use clap::Parser;
use std::{path::Path, process::ExitCode};

const RUNTIME_TOML_FILE_PATH: &str = "./mdbook-runtime.toml";

/// Start a coding session from a prompt held in a file.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// Close the session's workspace instead of starting one. Takes its panes
    /// with it, and ends the session running in them.
    #[arg(long)]
    close: bool,

    /// Values that win over the ones in the config file.
    #[command(flatten)]
    overrides: Overrides,
}

fn main() -> ExitCode {
    let args = Args::parse();

    let result = common::runtime::config_path(Path::new(RUNTIME_TOML_FILE_PATH))
        .map_err(ImplementError::from)
        .and_then(|config_path| {
            let mut config = Config::load(&config_path)?;

            config.apply(args.overrides);

            // Closing needs the label and nothing else, so it happens before the
            // work of reading a prompt or finding a directory that may be gone.
            if args.close {
                close_workspaces(&config)?;
                return Ok(None);
            }

            eprintln!(
                "config {}, starting in {}",
                config_path.display(),
                config.working_directory().display()
            );

            session::start(&config).map(Some)
        });

    match result {
        Ok(None) => ExitCode::SUCCESS,
        Ok(Some(placed)) => {
            println!(
                "started in herdr workspace {} ({})",
                placed.workspace_id, placed.terminal_id
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            common::error::report(&error);
            ExitCode::FAILURE
        }
    }
}

/// Close every herdr workspace this config would have opened.
///
/// Matched by label rather than by id, because the id was printed once at the
/// start of a run nobody kept. More than one can match after several runs, and
/// closing all of them is the point.
///
/// This ends whatever is running in those panes. Unlike the reviewers, a session
/// here may be mid-edit, so it is worth knowing what you are closing.
fn close_workspaces(config: &Config) -> Result<(), ImplementError> {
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
