use error_location::ErrorLocation;
use std::{
    io::Error as IoError,
    panic::Location,
    path::Path,
    process::{Command, ExitStatus},
};

pub type Result<T> = std::result::Result<T, Error>;

/// A configured command that would not run, or ran and failed.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Cannot run `{command}` {location}")]
    NotRunnable {
        command: String,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("Cannot run the shell `{program}` {location}")]
    ShellNotRunnable {
        program: &'static str,
        location: ErrorLocation,
        #[source]
        source: IoError,
    },

    #[error("Command `{command}` failed with {status} {location}")]
    Failed {
        command: String,
        status: ExitStatus,
        location: ErrorLocation,
    },
}

impl Error {
    #[track_caller]
    pub fn not_runnable(command: &str, source: IoError) -> Self {
        Self::NotRunnable {
            command: command.to_owned(),
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    fn shell_not_runnable(program: &'static str, source: IoError) -> Self {
        Self::ShellNotRunnable {
            program,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    #[track_caller]
    pub fn failed(command: &str, status: ExitStatus) -> Self {
        Self::Failed {
            command: command.to_owned(),
            status,
            location: ErrorLocation::from(Location::caller()),
        }
    }
}

/// Run each command in turn, from inside `directory`.
///
/// Commands go through a shell, so a line can use pipes, `&&`, globs and the
/// rest, the same as typing it there: `sh -c` on Unix, PowerShell on Windows,
/// where command lookup also finds `indexer` as `indexer.exe`.
///
/// Output is not captured: the child inherits this terminal, so a long setup
/// step shows its progress rather than going quiet for a minute.
///
/// The first one to fail stops the run and returns an error; the commands after
/// it never start.
pub fn commands(directory: &Path, commands: &[impl AsRef<str>]) -> Result<()> {
    for command in commands {
        let command = command.as_ref();

        let status = run_shell(directory, command)?;

        if !status.success() {
            return Err(Error::failed(command, status));
        }
    }

    Ok(())
}

/// Run one configured command line through the platform shell, inside
/// `directory`.
///
/// One shell, no fallback: which program runs a command line is part of the
/// error story, and a silent second choice would make the same config behave
/// differently between machines.
#[cfg(not(windows))]
fn run_shell(directory: &Path, command: &str) -> Result<ExitStatus> {
    Command::new("sh")
        .arg("-c")
        .arg(command)
        .current_dir(directory)
        .status()
        .map_err(|error| Error::shell_not_runnable("sh", error))
}

/// Windows has no `sh`, and `cmd` would refuse the configs' `./` prefixes and
/// never find `indexer` as `indexer.exe`. PowerShell does both: `./` resolves,
/// and command lookup tries the PATHEXT extensions, so `./.soul/indexer` finds
/// `.soul/indexer.exe`.
///
/// The trailing `exit` hands the last native command's status back, the way
/// `sh -c` would; without it pwsh reports its own success, and a failing
/// indexer would read as a passing command.
#[cfg(windows)]
fn run_shell(directory: &Path, command: &str) -> Result<ExitStatus> {
    let script = format!("{command}; if ($LASTEXITCODE) {{ exit $LASTEXITCODE }}");

    Command::new("pwsh")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &script,
        ])
        .current_dir(directory)
        .status()
        .map_err(|error| Error::shell_not_runnable("pwsh", error))
}
