mod config;
mod copy;
mod delete;
mod error;
mod paths;
mod worktree;

#[cfg(test)]
mod tests;

// ---------------------------------------------------------------------------------------------- //

use crate::{
    config::{Config, Overrides},
    error::WorktreeError,
};

// ---------------------------------------------------------------------------------------------- //

use clap::Parser;
use std::{path::Path, process::ExitCode};

const RUNTIME_TOML_FILE_PATH: &str = "./mdbook-runtime.toml";

/// Create a git worktree described by a `config.toml`'s `[worktree]` table.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// Remove the destination worktree from its source repo instead of
    /// creating one. Discards uncommitted changes in that worktree.
    #[arg(short, long)]
    remove: bool,

    /// Values that win over the ones in the config file.
    #[command(flatten)]
    overrides: Overrides,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let removing = args.remove;

    let result = common::runtime::active_config(Path::new(RUNTIME_TOML_FILE_PATH))
        .map_err(WorktreeError::from)
        .and_then(|config_path| Config::load(&config_path))
        .and_then(|mut config| {
            config.apply(args.overrides);

            if removing {
                worktree::remove(&config)?;
            } else {
                worktree::create(&config)?;
            }

            Ok(config)
        });

    match result {
        Ok(config) => {
            let verb = if removing { "removed" } else { "created" };
            println!("{verb} worktree at {}", config.destination.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            common::error::report(&error);
            ExitCode::FAILURE
        }
    }
}
