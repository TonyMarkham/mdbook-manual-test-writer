use crate::error::{ReviewError as Error, ReviewResult as Result};

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Where reports go inside the worktree unless the config says otherwise.
pub const REPORTS_DIRECTORY_NAME: &str = ".review";

/// The table in `config.toml` this tool reads.
pub const SECTION: &str = "review";

/// Command line values that override the matching `[review]` fields.
///
/// Paths given here are relative to the working directory, not the config file.
#[derive(Debug, clap::Args)]
pub struct Overrides {
    /// File holding the opening prompt for each reviewer.
    #[arg(short, long)]
    pub prompt: Option<PathBuf>,

    /// Worktree to review.
    #[arg(short, long)]
    pub directory: Option<PathBuf>,

    /// Plan the implementation was working from.
    #[arg(short, long)]
    pub target_plan: Option<PathBuf>,

    /// Doc to list in place of `<reference-docs>` in the prompt. Repeat the flag
    /// for more than one. Replaces the whole `reference_docs` list.
    #[arg(short, long = "reference-doc", value_name = "PATH")]
    pub reference_docs: Vec<PathBuf>,

    /// Directory the reports and the diff are written to, relative to the
    /// worktree root.
    #[arg(short = 'o', long)]
    pub reports: Option<PathBuf>,

    /// Path to leave out of the diff, relative to the worktree root. Repeat the
    /// flag for more than one. Replaces the whole `exclude` list in the config.
    #[arg(short = 'e', long = "exclude", value_name = "PATH")]
    pub exclude: Vec<PathBuf>,

    /// Shell command to run in the worktree before any reviewer starts. Repeat
    /// the flag for more than one, they run in order. Replaces the whole
    /// `commands` list in the config.
    #[arg(short = 'C', long = "command", value_name = "COMMAND")]
    pub commands: Vec<String>,

    /// Run this one audit lens instead of all of them.
    #[arg(short = 'L', long)]
    pub lens: Option<String>,

    /// Name for the herdr workspace. Defaults to the worktree's own name.
    #[arg(short, long)]
    pub label: Option<String>,

    /// Program to start.
    #[arg(short = 'x', long)]
    pub program: Option<String>,

    /// Argument to pass before the prompt. Repeat the flag for more than one.
    /// Replaces the whole `args` list in the config.
    #[arg(short, long = "arg", value_name = "ARG", allow_hyphen_values = true)]
    pub args: Vec<String>,

    /// Let the reviewers skip every permission check.
    #[arg(long, overrides_with = "no_dangerously_approve")]
    pub dangerously_approve: bool,

    /// Keep the reviewers' permission checks, whatever the config file says.
    #[arg(long, overrides_with = "dangerously_approve")]
    pub no_dangerously_approve: bool,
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
    review: Option<Config>,
}

/// Contents of the `[review]` table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// File holding the opening prompt for each reviewer.
    pub prompt: PathBuf,

    /// Worktree to review. Defaults to `[worktree].destination`.
    #[serde(default)]
    pub directory: Option<PathBuf>,

    /// Plan the implementation was working from.
    ///
    /// Left as written, like `reference_docs`: the reviewer reads it from the
    /// worktree, not from beside this config.
    #[serde(default)]
    pub target_plan: Option<PathBuf>,

    /// Docs listed in place of `<reference-docs>` in the prompt.
    #[serde(default)]
    pub reference_docs: Vec<PathBuf>,

    /// Directory the reports and the diff are written to, relative to the
    /// worktree root rather than to this config file.
    ///
    /// Defaults to `.review`. Living in the tree is fine because the diff
    /// excludes this directory, so a second pass does not review the first
    /// pass's reports.
    #[serde(default)]
    pub reports: Option<PathBuf>,

    /// Paths left out of the diff, relative to the worktree root.
    ///
    /// For scaffolding a worktree carries that was never part of the work: the
    /// agent and skill files copied in, tooling directories, and so on. Covers
    /// deletions as well as additions, which a `.gitignore` in the worktree
    /// cannot — an ignore rule only governs untracked files.
    #[serde(default)]
    pub exclude: Vec<PathBuf>,

    /// Name for the herdr workspace. Set this to name the workspace outright,
    /// ignoring the stub and suffix below.
    #[serde(default)]
    pub label: Option<String>,

    /// Start of the workspace name. Usually left to `[global]`, so one line
    /// names every workspace in the run.
    #[serde(default)]
    pub label_stub: Option<String>,

    /// What follows the stub in the workspace name.
    #[serde(default)]
    pub label_suffix: Option<String>,

    /// Program to start. Defaults to `claude`.
    #[serde(default)]
    pub program: Option<String>,

    /// Arguments passed before the prompt, such as `--agent`.
    #[serde(default)]
    pub args: Vec<String>,

    /// Shell commands run in the worktree before any reviewer starts.
    ///
    /// For refreshing whatever the reviewers are about to query — a code index,
    /// a documentation index — so they read the tree as it is now rather than as
    /// it was when the worktree was made.
    #[serde(default)]
    pub commands: Vec<String>,

    /// Whether the reviewers skip every permission check.
    ///
    /// Unset takes `[global]`'s answer; set here is the answer.
    #[serde(default)]
    pub dangerously_approve: Option<bool>,

    /// One audit lens instead of all of them. Command line only.
    #[serde(skip, default)]
    pub lens: Option<String>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).map_err(|source| Error::config_read(path, source))?;

        let document: Document =
            toml::from_str(&text).map_err(|source| Error::config_parse(path, source))?;

        let mut config = document
            .review
            .ok_or_else(|| Error::config_section(path, SECTION))?;

        config.inherit(&document.global);

        // Relative paths are relative to the config file, not the working directory.
        //
        // `reports` is the exception and is left alone: it names a place inside
        // the tree being reviewed, so it is measured from the worktree instead.
        // See `reports_directory`.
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

        if self.reports.is_none() {
            self.reports = global.reports.clone();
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

        if overrides.reports.is_some() {
            self.reports = overrides.reports;
        }

        if overrides.label.is_some() {
            self.label = overrides.label;
        }

        if overrides.program.is_some() {
            self.program = overrides.program;
        }

        if overrides.lens.is_some() {
            self.lens = overrides.lens;
        }

        // An empty list means the flag was not given, so the config's list stands.
        if !overrides.reference_docs.is_empty() {
            self.reference_docs = overrides.reference_docs;
        }

        if !overrides.exclude.is_empty() {
            self.exclude = overrides.exclude;
        }

        if !overrides.commands.is_empty() {
            self.commands = overrides.commands;
        }

        if !overrides.args.is_empty() {
            self.args = overrides.args;
        }

        // Neither flag given leaves the config's answer alone. The two cannot
        // both be set: clap makes the later one on the command line win.
        if overrides.dangerously_approve {
            self.dangerously_approve = Some(true);
        }

        if overrides.no_dangerously_approve {
            self.dangerously_approve = Some(false);
        }
    }

    /// Whether the reviewers skip every permission check, defaulting to no.
    pub fn dangerously_approve(&self) -> bool {
        self.dangerously_approve.unwrap_or(false)
    }

    /// Program to start, falling back to `claude`.
    pub fn program_name(&self) -> &str {
        self.program.as_deref().unwrap_or("claude")
    }

    /// Worktree to review, falling back to where the user is standing.
    pub fn working_directory(&self) -> &Path {
        self.directory.as_deref().unwrap_or(Path::new("."))
    }

    /// Where reports and the diff go, falling back to `.review` in the worktree.
    ///
    /// Measured from the worktree root, wherever the setting came from. The
    /// config file and the shell are both the wrong anchor for a path naming a
    /// place inside the tree under review, and using either would move the
    /// reports when you ran the same config from somewhere else.
    pub fn reports_directory(&self, worktree: &Path) -> PathBuf {
        worktree.join(
            self.reports
                .clone()
                .unwrap_or_else(|| PathBuf::from(REPORTS_DIRECTORY_NAME)),
        )
    }

    /// Name for the workspace, falling back to the worktree it opens on.
    pub fn workspace_label(&self, worktree: &Path) -> String {
        common::config::workspace_label(
            self.label.as_deref(),
            self.label_stub.as_deref(),
            self.label_suffix.as_deref(),
            worktree,
        )
    }
}
