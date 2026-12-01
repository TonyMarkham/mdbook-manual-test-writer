use crate::error::{AggregateError as Error, AggregateResult as Result};

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Where reports live inside the worktree unless the config says otherwise.
/// Matches `review`, because this reads what that wrote.
pub const REPORTS_DIRECTORY_NAME: &str = ".review";

/// What the consolidated document is called inside the pass directory.
pub const AGGREGATE_FILE_NAME: &str = "aggregate.md";

/// What the implementer's answer is called inside the pass directory.
///
/// Written by `address`, read here: a finding re-raised after it was disputed
/// with evidence is a different thing from one re-raised after it was ignored,
/// and only that file says which happened.
pub const RESPONSE_FILE_NAME: &str = "response.md";

/// Consecutive clean passes that mean the implementation has converged.
///
/// Three passes in a row is this repository's figure (`AGENTS.md`, Purpose).
/// Each clean pass is every lens finding nothing on the same tree.
pub const DEFAULT_CONVERGENCE_PASSES: u32 = 3;

fn default_convergence_passes() -> u32 {
    DEFAULT_CONVERGENCE_PASSES
}

/// The table in `config.toml` this tool reads.
pub const SECTION: &str = "aggregate";

/// Command line values that override the matching `[aggregate]` fields.
#[derive(Debug, clap::Args)]
pub struct Overrides {
    /// File holding the opening prompt.
    #[arg(short, long)]
    pub prompt: Option<PathBuf>,

    /// Worktree whose reviews are being aggregated.
    #[arg(short, long)]
    pub directory: Option<PathBuf>,

    /// Plan the implementation was working from.
    #[arg(short, long)]
    pub target_plan: Option<PathBuf>,

    /// Directory the reviews were written to, relative to the worktree root.
    #[arg(short = 'o', long)]
    pub reports: Option<PathBuf>,

    /// Pass to aggregate. Defaults to the highest one present.
    #[arg(short = 'P', long)]
    pub pass: Option<u32>,

    /// Aggregate a pass even when a lens has not written its report.
    #[arg(long)]
    pub allow_unfinished: bool,

    /// Consecutive clean passes that count as converged.
    #[arg(short = 'n', long)]
    pub convergence_passes: Option<u32>,

    /// Name for the herdr workspace. Defaults to the worktree's own name.
    #[arg(short, long)]
    pub label: Option<String>,

    /// Program to start.
    #[arg(short = 'x', long)]
    pub program: Option<String>,

    /// Argument to pass before the prompt. Repeat the flag for more than one.
    #[arg(short, long = "arg", value_name = "ARG", allow_hyphen_values = true)]
    pub args: Vec<String>,

    /// Let the session skip every permission check.
    #[arg(long, overrides_with = "no_dangerously_approve")]
    pub dangerously_approve: bool,

    /// Keep the session's permission checks, whatever the config file says.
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
    aggregate: Option<Config>,
}

/// Contents of the `[aggregate]` table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// File holding the opening prompt.
    pub prompt: PathBuf,

    /// Worktree whose reviews are being aggregated. Defaults to
    /// `[worktree].destination`.
    #[serde(default)]
    pub directory: Option<PathBuf>,

    /// Plan the implementation was working from. Passed through as written.
    #[serde(default)]
    pub target_plan: Option<PathBuf>,

    /// Directory the reviews were written to, relative to the worktree root.
    #[serde(default)]
    pub reports: Option<PathBuf>,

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

    /// Consecutive clean passes that mean the implementation has converged.
    ///
    /// The reviewers are the only check on the tree, so this is how much
    /// agreement you want before trusting it. Lowering it to one buys speed by
    /// accepting a single lens's clean report as the whole answer.
    #[serde(default = "default_convergence_passes")]
    pub convergence_passes: u32,

    /// Whether the session skips every permission check.
    ///
    /// Unset takes `[global]`'s answer; set here is the answer.
    #[serde(default)]
    pub dangerously_approve: Option<bool>,

    /// Pass to aggregate. Command line only.
    #[serde(skip, default)]
    pub pass: Option<u32>,

    /// Whether an unfinished pass may be aggregated. Command line only: it
    /// weakens a check, so it should be asked for each time.
    #[serde(skip, default)]
    pub allow_unfinished: bool,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).map_err(|source| Error::config_read(path, source))?;

        let document: Document =
            toml::from_str(&text).map_err(|source| Error::config_parse(path, source))?;

        let mut config = document
            .aggregate
            .ok_or_else(|| Error::config_section(path, SECTION))?;

        config.inherit(&document.global);

        // Relative paths are relative to the config file, not the working
        // directory. `reports` is the exception; see `reports_directory`.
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

        if overrides.pass.is_some() {
            self.pass = overrides.pass;
        }

        if let Some(passes) = overrides.convergence_passes {
            self.convergence_passes = passes;
        }

        if !overrides.args.is_empty() {
            self.args = overrides.args;
        }

        self.allow_unfinished = overrides.allow_unfinished;

        if overrides.dangerously_approve {
            self.dangerously_approve = Some(true);
        }

        if overrides.no_dangerously_approve {
            self.dangerously_approve = Some(false);
        }
    }

    /// Whether the session skips every permission check, defaulting to no.
    pub fn dangerously_approve(&self) -> bool {
        self.dangerously_approve.unwrap_or(false)
    }

    /// Program to start, falling back to `claude`.
    pub fn program_name(&self) -> &str {
        self.program.as_deref().unwrap_or("claude")
    }

    /// Worktree to work in, falling back to where the user is standing.
    pub fn working_directory(&self) -> &Path {
        self.directory.as_deref().unwrap_or(Path::new("."))
    }

    /// Where the reviews are, measured from the worktree root.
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
