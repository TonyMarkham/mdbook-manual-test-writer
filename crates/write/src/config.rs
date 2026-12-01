use crate::error::{WriteError as Error, WriteResult as Result};

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Where reviews live inside the worktree unless the config says otherwise.
/// Matches `review`, because this reads the diff that wrote.
pub const REPORTS_DIRECTORY_NAME: &str = ".review";

/// Appended to the input plan's name to make the output's.
pub const MATURE_SUFFIX: &str = "-mature";

/// The table in `config.toml` this tool reads.
pub const SECTION: &str = "write";

/// Command line values that override the matching `[write]` fields.
#[derive(Debug, clap::Args)]
pub struct Overrides {
    /// File holding the opening prompt.
    #[arg(short, long)]
    pub prompt: Option<PathBuf>,

    /// Worktree holding the settled implementation.
    #[arg(short, long)]
    pub directory: Option<PathBuf>,

    /// Plan the implementation was working from. The output is named after it.
    #[arg(short, long)]
    pub target_plan: Option<PathBuf>,

    /// Repository the plan is written into. Defaults to `[worktree].source`.
    #[arg(short = 'S', long)]
    pub source: Option<PathBuf>,

    /// Directory the reviews were written to, relative to the worktree root.
    #[arg(short = 'o', long)]
    pub reports: Option<PathBuf>,

    /// Pass whose diff to write from. Defaults to the highest one present.
    #[arg(short = 'P', long)]
    pub pass: Option<u32>,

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
    write: Option<Config>,
}

/// Contents of the `[write]` table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// File holding the opening prompt.
    pub prompt: PathBuf,

    /// Worktree holding the settled implementation. Defaults to
    /// `[worktree].destination`.
    #[serde(default)]
    pub directory: Option<PathBuf>,

    /// Plan the implementation was working from.
    ///
    /// Required in practice: the output file is named after it. Left as written,
    /// because it names a file in the worktree.
    #[serde(default)]
    pub target_plan: Option<PathBuf>,

    /// Repository the plan is written into.
    ///
    /// Defaults to `[worktree].source`. This is the one write outside the
    /// worktree in the whole arrangement, and it has to be: the worktree is
    /// deleted and the plan is the deliverable.
    #[serde(default)]
    pub source: Option<PathBuf>,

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

    /// Arguments passed before the prompt.
    #[serde(default)]
    pub args: Vec<String>,

    /// Whether the session skips every permission check.
    ///
    /// Unset takes `[global]`'s answer; set here is the answer.
    #[serde(default)]
    pub dangerously_approve: Option<bool>,

    /// Pass whose diff to write from. Command line only.
    #[serde(skip, default)]
    pub pass: Option<u32>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).map_err(|source| Error::config_read(path, source))?;

        let document: Document =
            toml::from_str(&text).map_err(|source| Error::config_parse(path, source))?;

        let mut config = document
            .write
            .ok_or_else(|| Error::config_section(path, SECTION))?;

        config.inherit(&document.global);

        // Relative paths are relative to the config file, not the working
        // directory. `reports` is the exception; see `reports_directory`.
        let base = path.parent().unwrap_or(Path::new("."));
        config.prompt = base.join(&config.prompt);
        config.directory = config.directory.map(|directory| base.join(directory));
        config.source = config.source.map(|source| base.join(source));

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

        if overrides.source.is_some() {
            self.source = overrides.source;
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

        if !overrides.args.is_empty() {
            self.args = overrides.args;
        }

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

    /// Worktree to read, falling back to where the user is standing.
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

    /// Where the plan is written: beside the input plan, in the source
    /// repository, with `-mature` before the extension.
    ///
    /// `vs-510.md` becomes `<source>/vs-510-mature.md`. The input plan's own
    /// directories are kept, so a plan under `docs/plans/` stays there.
    pub fn output(&self, source: &Path) -> Result<PathBuf> {
        let plan = self
            .target_plan
            .as_ref()
            .ok_or_else(Error::no_target_plan)?;

        let stem = plan
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .ok_or_else(Error::no_target_plan)?;

        let name = match plan.extension() {
            Some(extension) => format!("{stem}{MATURE_SUFFIX}.{}", extension.to_string_lossy()),
            None => format!("{stem}{MATURE_SUFFIX}"),
        };

        Ok(match plan.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => source.join(parent).join(name),
            _ => source.join(name),
        })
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
