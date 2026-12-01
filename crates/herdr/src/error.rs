use error_location::ErrorLocation;
use std::io::Error as IoError;
use std::panic::Location;
use std::process::ExitStatus;

pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong talking to the `herdr` command.
#[derive(thiserror::Error, Debug)]
pub enum Error {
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

    #[error("`{command}` said something this tool cannot read: {detail} {location}")]
    UnreadableReply {
        command: String,
        detail: String,
        location: ErrorLocation,
    },

    #[error("the opening prompt never reached agent `{agent}` {location}")]
    PromptLost {
        agent: String,
        location: ErrorLocation,
    },
}

impl Error {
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

    #[track_caller]
    pub fn unreadable_reply(command: String, detail: String) -> Self {
        Self::UnreadableReply {
            command,
            detail,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub fn prompt_lost(agent: String) -> Self {
        Self::PromptLost {
            agent,
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
