use error_location::ErrorLocation;
use serde::Deserialize;
use std::{
    io::Error as IoError,
    panic::Location,
    path::{Path, PathBuf},
};
use toml::de::Error as TomlError;

pub type Result<T> = std::result::Result<T, Error>;

/// Name of the file that says which config is in effect, as looked for beside
/// the caller and inside a prepared worktree.
pub const FILE_NAME: &str = "mdbook-runtime.toml";

/// Answering the runtime selection failed.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Cannot read runtime `{path}` {location}")]
    Read {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("Cannot parse runtime `{path}` {location}")]
    Parse {
        path: PathBuf,
        location: ErrorLocation,
        #[source]
        source: Box<TomlError>,
    },

    #[error("Runtime `{path}` has no `[{profile}]` table for the active profile {location}")]
    NoProfile {
        path: PathBuf,
        profile: String,
        location: ErrorLocation,
    },
}

impl Error {
    #[track_caller]
    fn read(path: &Path, source: IoError) -> Self {
        Self::Read {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    fn parse(path: &Path, source: TomlError) -> Self {
        Self::Parse {
            path: path.to_path_buf(),
            location: ErrorLocation::from(Location::caller()),
            source: Box::new(source),
        }
    }

    #[track_caller]
    fn no_profile(path: &Path, profile: &str) -> Self {
        Self::NoProfile {
            path: path.to_path_buf(),
            profile: profile.to_owned(),
            location: ErrorLocation::from(Location::caller()),
        }
    }
}

/// What `mdbook-runtime.toml` holds.
///
/// One table per session layer the repository runs, each naming the config
/// file its tools read, and `active` saying which layer is in effect. Only the
/// `claude` layer is known: any other table is rejected rather than ignored,
/// so a misspelt one stops the run instead of quietly doing nothing, and any
/// other `active` value is an error.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    active: String,

    #[serde(default)]
    claude: Option<Profile>,
}

/// One session layer's entry in `mdbook-runtime.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    config: PathBuf,
}

/// The config file the runtime file at `path` puts in effect.
///
/// The answer is relative to the runtime file's own directory, or absolute
/// when that directory was. The config file itself is not read here: a missing
/// or unparsable one is reported by whoever loads it next, which already has
/// an error for exactly that.
pub fn active_config(path: &Path) -> Result<PathBuf> {
    let text = std::fs::read_to_string(path).map_err(|source| Error::read(path, source))?;

    let document: Document = toml::from_str(&text).map_err(|source| Error::parse(path, source))?;

    let profile = document.active.as_str();
    let table = match profile {
        "claude" => document.claude,
        _ => return Err(Error::no_profile(path, profile)),
    };

    let table = table.ok_or_else(|| Error::no_profile(path, profile))?;

    // Relative paths are relative to the runtime file, same as a config's are.
    let base = path.parent().unwrap_or(Path::new("."));

    Ok(base.join(table.config))
}

/// The config file the session tools read, given the runtime file `here`.
///
/// A prepared worktree may carry its own `mdbook-runtime.toml`, and that one
/// describes the job better than the general copy kept beside the tool. The
/// worktree is found the way everything else finds it: `[worktree].destination`
/// in the config this runtime puts in effect, with a missing or unreadable one
/// meaning "no worktree".
///
/// Order: `<worktree>/mdbook-runtime.toml` when it is there, else `here`'s answer.
pub fn config_path(here: &Path) -> Result<PathBuf> {
    let config = active_config(here)?;

    if let Some(worktree) = crate::config::destination(&config) {
        let candidate = worktree.join(FILE_NAME);

        if candidate.is_file() {
            return active_config(&candidate);
        }
    }

    Ok(config)
}
