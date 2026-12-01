use crate::error::{ImplementError as Error, ImplementResult as Result};

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// The table in `config.toml` this tool reads.
pub const SECTION: &str = "implement";

/// Command line values that override the matching `[implement]` fields.
///
/// Paths given here are relative to the working directory, not the config file.
#[derive(Debug, clap::Args)]
pub struct Overrides {
    /// File holding the opening prompt for the session.
    #[arg(short, long)]
    pub prompt: Option<PathBuf>,

    /// Directory to start the session in.
    #[arg(short, long)]
    pub directory: Option<PathBuf>,

    /// Plan to put in place of `<plan-path>` in the prompt.
    #[arg(short, long)]
    pub target_plan: Option<PathBuf>,

    /// Name for the herdr workspace. Defaults to the directory's own name.
    #[arg(short, long)]
    pub label: Option<String>,

    /// Doc to list in place of `<reference-docs>` in the prompt. Repeat the flag
    /// for more than one. Replaces the whole `reference_docs` list.
    #[arg(short, long = "reference-doc", value_name = "PATH")]
    pub reference_docs: Vec<PathBuf>,

    /// Let the session skip every permission check.
    ///
    /// Adds `--dangerously-skip-permissions`, which only makes sense for
    /// `claude`. Reasonable here because the worktree is disposable, and not
    /// reasonable anywhere you would mind losing.
    #[arg(long, overrides_with = "no_dangerously_approve")]
    pub dangerously_approve: bool,

    /// Keep the session's permission checks, whatever the config file says.
    #[arg(long, overrides_with = "dangerously_approve")]
    pub no_dangerously_approve: bool,

    /// Program to start.
    #[arg(short = 'x', long)]
    pub program: Option<String>,

    /// Argument to pass before the prompt. Repeat the flag for more than one.
    /// Replaces the whole `args` list in the config.
    ///
    /// The values passed here are the target program's own flags, so they start
    /// with dashes and must not be read as flags of this one.
    #[arg(short, long = "arg", value_name = "ARG", allow_hyphen_values = true)]
    pub args: Vec<String>,
}

/// A whole `config.toml`, of which this tool reads three tables.
///
/// Every other `[binary]` table is ignored rather than rejected: one file
/// describes the whole run, and each tool only knows its own share of it.
#[derive(Debug, Deserialize)]
struct Document {
    #[serde(default)]
    global: common::config::Global,

    #[serde(default)]
    worktree: common::config::Worktree,

    #[serde(default)]
    implement: Option<Config>,
}

/// Contents of the `[implement]` table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// File holding the opening prompt for the session.
    pub prompt: PathBuf,

    /// Directory to start the session in. Defaults to the prepared worktree,
    /// and then to where you are standing.
    #[serde(default)]
    pub directory: Option<PathBuf>,

    /// Plan to put in place of `<plan-path>` in the prompt. The substitution
    /// happens in memory; the prompt file on disk is never written.
    ///
    /// Left as written, not resolved against this config file: the session
    /// reads it from the directory it starts in, not from here.
    #[serde(default)]
    pub target_plan: Option<PathBuf>,

    /// Name for the herdr workspace this session opens in. Set this to name the
    /// workspace outright, ignoring the stub and suffix below.
    #[serde(default)]
    pub label: Option<String>,

    /// Start of the workspace name. Usually left to `[global]`, so one line
    /// names every workspace in the run.
    #[serde(default)]
    pub label_stub: Option<String>,

    /// What follows the stub in the workspace name. Left out here, so the tool
    /// that runs first gets the bare stub.
    #[serde(default)]
    pub label_suffix: Option<String>,

    /// Docs to list in place of `<reference-docs>` in the prompt.
    ///
    /// Left as written, like `target_plan`: the session reads them from the
    /// directory it starts in, not from beside this config.
    #[serde(default)]
    pub reference_docs: Vec<PathBuf>,

    /// Program to start. Defaults to `claude`.
    #[serde(default)]
    pub program: Option<String>,

    /// Arguments passed before the prompt, such as `--agent`.
    #[serde(default)]
    pub args: Vec<String>,

    /// Whether the session skips every permission check.
    ///
    /// Unset takes `[global]`'s answer; set here is the answer.
    #[serde(default)]
    pub dangerously_approve: Option<bool>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).map_err(|source| Error::config_read(path, source))?;

        let document: Document =
            toml::from_str(&text).map_err(|source| Error::config_parse(path, source))?;

        let mut config = document
            .implement
            .ok_or_else(|| Error::config_section(path, SECTION))?;

        config.inherit(&document.global);

        // Relative paths are relative to the config file, not the working directory.
        let base = path.parent().unwrap_or(Path::new("."));
        config.prompt = base.join(&config.prompt);
        config.directory = config.directory.map(|directory| base.join(directory));

        // Only as a default. An explicit `directory` in this table, or on the
        // command line, has the last word.
        if config.directory.is_none() {
            config.directory = document
                .worktree
                .destination
                .map(|destination| base.join(destination));
        }

        Ok(config)
    }

    /// Take anything this table left unset from `[global]`.
    fn inherit(&mut self, global: &common::config::Global) {
        if self.target_plan.is_none() {
            self.target_plan = global.target_plan.clone();
        }

        if self.label_stub.is_none() {
            self.label_stub = global.label_stub.clone();
        }

        // An empty list means the table said nothing, so the global list stands.
        if self.reference_docs.is_empty() {
            self.reference_docs = global.reference_docs.clone();
        }

        if self.dangerously_approve.is_none() {
            self.dangerously_approve = global.dangerously_approve;
        }
    }

    /// Replace any field the user set on the command line.
    pub fn apply(&mut self, overrides: Overrides) {
        if let Some(prompt) = overrides.prompt {
            self.prompt = prompt;
        }

        if overrides.directory.is_some() {
            self.directory = overrides.directory;
        }

        if overrides.target_plan.is_some() {
            self.target_plan = overrides.target_plan;
        }

        if overrides.label.is_some() {
            self.label = overrides.label;
        }

        // An empty list means the flag was not given, so the config's list stands.
        if !overrides.reference_docs.is_empty() {
            self.reference_docs = overrides.reference_docs;
        }

        // Neither flag given leaves the config's answer alone. The two cannot
        // both be set: clap makes the later one on the command line win.
        if overrides.dangerously_approve {
            self.dangerously_approve = Some(true);
        }

        if overrides.no_dangerously_approve {
            self.dangerously_approve = Some(false);
        }

        if overrides.program.is_some() {
            self.program = overrides.program;
        }

        // An empty list means the flag was not given, so the config's list stands.
        if !overrides.args.is_empty() {
            self.args = overrides.args;
        }
    }

    /// Program to start, falling back to `claude`.
    pub fn program_name(&self) -> &str {
        self.program.as_deref().unwrap_or("claude")
    }

    /// Directory to start in, falling back to where the user is standing.
    pub fn working_directory(&self) -> &Path {
        self.directory.as_deref().unwrap_or(Path::new("."))
    }

    /// Whether the session skips every permission check, defaulting to no.
    pub fn dangerously_approve(&self) -> bool {
        self.dangerously_approve.unwrap_or(false)
    }

    /// Name for the workspace, falling back to the directory it opens on.
    ///
    /// A workspace per worktree only helps if you can tell them apart in the
    /// sidebar, and the stub the whole run shares is what does that.
    pub fn workspace_label(&self, directory: &Path) -> String {
        common::config::workspace_label(
            self.label.as_deref(),
            self.label_stub.as_deref(),
            self.label_suffix.as_deref(),
            directory,
        )
    }
}
