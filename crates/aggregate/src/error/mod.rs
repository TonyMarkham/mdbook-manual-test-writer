mod result;

// ---------------------------------------------------------------------------------------------- //

pub use Error as AggregateError;
pub use result::Result as AggregateResult;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;
use std::io::Error as IoError;
use std::panic::Location;
use std::path::{Path, PathBuf};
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

    #[error("No reviews to aggregate under `{path}` {location}")]
    NoPasses {
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error("Pass {index} has no reports in `{path}` {location}")]
    PassEmpty {
        index: u32,
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error(
        "Pass {index} is not finished: {missing} of {total} lenses have not written a report {location}"
    )]
    PassUnfinished {
        index: u32,
        missing: usize,
        total: usize,
        location: ErrorLocation,
    },

    #[error("Cannot read `{path}` {location}")]
    Unreadable {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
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
    pub fn no_passes(path: &Path) -> Self {
        Self::NoPasses {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn pass_empty(index: u32, path: &Path) -> Self {
        Self::PassEmpty {
            index,
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn pass_unfinished(index: u32, missing: usize, total: usize) -> Self {
        Self::PassUnfinished {
            index,
            missing,
            total,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn unreadable(path: &Path, source: IoError) -> Self {
        Self::Unreadable {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }
}
