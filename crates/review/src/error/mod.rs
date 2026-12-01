mod result;

// ---------------------------------------------------------------------------------------------- //

pub use Error as ReviewError;
pub use result::Result as ReviewResult;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;
use std::{
    io::Error as IoError,
    num::TryFromIntError,
    panic::Location,
    path::{Path, PathBuf},
    process::ExitStatus,
};
use toml::de::Error as TomlError;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Cannot read config `{path}` {location}")]
    ConfigRead {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("Cannot parse config `{path}` {location}")]
    ConfigParse {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: Box<TomlError>,
    },

    #[error("Config `{path}` has no `[{section}]` table {location}")]
    ConfigSection {
        path: PathBuf,
        section: &'static str,
        location: ErrorLocation,
    },

    #[error("Cannot read prompt `{path}` {location}")]
    PromptRead {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("Prompt `{path}` is empty {location}")]
    PromptEmpty {
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error("Prompt `{path}` has no `{placeholder}` to fill {location}")]
    PlaceholderMissing {
        path: PathBuf,
        placeholder: &'static str,
        location: ErrorLocation,
    },

    #[error("Directory `{path}` not found {location}")]
    DirectoryNotFound {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("`{path}` is not a git worktree {location}")]
    NotAWorktree {
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error("Nothing to review: `{path}` is unchanged from `{base}` {location}")]
    NothingToReview {
        path: PathBuf,
        base: String,
        location: ErrorLocation,
    },

    #[error("Cannot write the diff to `{path}` {location}")]
    DiffWrite {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("`{name}` is not one of the audit lenses {location}")]
    UnknownLens {
        name: String,
        location: ErrorLocation,
    },

    #[error("the reviewer grid left lens {lens} without a pane {location}")]
    LayoutIncomplete {
        lens: usize,
        location: ErrorLocation,
    },

    #[error("cannot lay out a grid for {lenses} reviewers without overflowing {location}")]
    LayoutOverflow {
        lenses: usize,
        location: ErrorLocation,
    },

    #[error("cannot work out pane widths for {lenses} reviewers {location}")]
    LayoutTooLarge {
        lenses: usize,
        location: ErrorLocation,
        #[source]
        source: TryFromIntError,
    },

    #[error("Cannot run `{command}` {location}")]
    NotRunnable {
        command: String,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("`{command}` exited with {status}: {detail} {location}")]
    Failed {
        command: String,
        detail: String,
        status: ExitStatus,
        location: ErrorLocation,
    },

    #[error(transparent)]
    Run {
        #[from]
        source: common::run::Error,
    },

    #[error(transparent)]
    Herdr {
        #[from]
        source: herdr::Error,
    },

    #[error(transparent)]
    Runtime {
        #[from]
        source: common::runtime::Error,
    },
}

impl Error {
    #[track_caller]
    pub fn config_read(path: &Path, source: IoError) -> Self {
        Self::ConfigRead {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn config_parse(path: &Path, source: TomlError) -> Self {
        Self::ConfigParse {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source: Box::new(source),
        }
    }

    #[track_caller]
    pub fn config_section(path: &Path, section: &'static str) -> Self {
        Self::ConfigSection {
            path: path.to_path_buf(),
            section,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn prompt_read(path: &Path, source: IoError) -> Self {
        Self::PromptRead {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn prompt_empty(path: &Path) -> Self {
        Self::PromptEmpty {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn placeholder_missing(path: &Path, placeholder: &'static str) -> Self {
        Self::PlaceholderMissing {
            path: path.to_path_buf(),
            placeholder,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn directory_not_found(path: &Path, source: IoError) -> Self {
        Self::DirectoryNotFound {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn not_a_worktree(path: &Path) -> Self {
        Self::NotAWorktree {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn nothing_to_review(path: &Path, base: &str) -> Self {
        Self::NothingToReview {
            path: path.to_path_buf(),
            base: base.to_owned(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn diff_write(path: &Path, source: IoError) -> Self {
        Self::DiffWrite {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn unknown_lens(name: &str) -> Self {
        Self::UnknownLens {
            name: name.to_owned(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn layout_incomplete(lens: usize) -> Self {
        Self::LayoutIncomplete {
            lens,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn layout_overflow(lenses: usize) -> Self {
        Self::LayoutOverflow {
            lenses,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn layout_too_large(lenses: usize, source: TryFromIntError) -> Self {
        Self::LayoutTooLarge {
            lenses,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn not_runnable(command: String, source: IoError) -> Self {
        Self::NotRunnable {
            command,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn failed(command: String, detail: String, status: ExitStatus) -> Self {
        Self::Failed {
            command,
            detail,
            status,
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
