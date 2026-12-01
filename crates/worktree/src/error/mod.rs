mod result;

// ---------------------------------------------------------------------------------------------- //

pub use Error as WorktreeError;
pub use result::Result as WorktreeResult;

// ---------------------------------------------------------------------------------------------- //

use error_location::ErrorLocation;
use std::io::Error as IoError;
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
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

    #[error("Source repository `{path}` not found {location}")]
    SourceNotFound {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("`{path}` is not a git repository {location}")]
    NotAGitRepository {
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error("Destination `{path}` already exists {location}")]
    DestinationExists {
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error("Cannot run `{command}` {location}")]
    GitNotRunnable {
        command: String,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("`{command}` failed with {status} {location}")]
    GitFailed {
        command: String,
        status: ExitStatus,
        location: ErrorLocation,
    },

    #[error("Cannot read copy source `{path}` {location}")]
    CopySourceUnreadable {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("Cannot read a directory name from `{path}` {location}")]
    CopyNameNotDerivable {
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error("Copy target `{path}` must stay inside the worktree {location}")]
    CopyTargetEscapes {
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error("Delete path `{path}` must stay inside the worktree {location}")]
    DeletePathEscapes {
        path: PathBuf,
        location: ErrorLocation,
    },

    #[error("Cannot delete `{path}` {location}")]
    DeleteFailed {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("Cannot copy `{from}` to `{to}` {location}")]
    CopyFailed {
        from: PathBuf,
        to: PathBuf,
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
    pub fn source_not_found(path: &Path, source: IoError) -> Self {
        Self::SourceNotFound {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn not_a_git_repository(path: &Path) -> Self {
        Self::NotAGitRepository {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn destination_exists(path: &Path) -> Self {
        Self::DestinationExists {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn git_not_runnable(command: String, source: IoError) -> Self {
        Self::GitNotRunnable {
            command,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn git_failed(command: String, status: ExitStatus) -> Self {
        Self::GitFailed {
            command,
            status,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn copy_source_unreadable(path: &Path, source: IoError) -> Self {
        Self::CopySourceUnreadable {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn copy_name_not_derivable(path: &Path) -> Self {
        Self::CopyNameNotDerivable {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn copy_target_escapes(path: &Path) -> Self {
        Self::CopyTargetEscapes {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn delete_path_escapes(path: &Path) -> Self {
        Self::DeletePathEscapes {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn delete_failed(path: &Path, source: IoError) -> Self {
        Self::DeleteFailed {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn copy_failed(from: &Path, to: &Path, source: IoError) -> Self {
        Self::CopyFailed {
            from: from.to_path_buf(),
            to: to.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }
}
