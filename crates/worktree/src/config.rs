use crate::error::{WorktreeError, WorktreeResult};

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// The table in `config.toml` this tool reads.
pub const SECTION: &str = "worktree";

/// One file or folder copied to a path you name, rather than under its own name.
///
/// For things that have to be born in the worktree and cannot exist here. A
/// `.claude/settings.json` enabling this repository's MCP servers is the case
/// this was built for: put it in the source repository's own `.claude/` and the
/// tooling here tries to start servers that do not exist locally. The other is
/// a target's gitignored `.claude/skills/`, which a worktree made from git
/// never has.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyTo {
    /// File or folder to read, relative to this config file.
    pub from: PathBuf,

    /// Where it lands, relative to the worktree root.
    pub to: PathBuf,
}

/// Command line values that override the matching `[worktree]` fields.
///
/// Paths given here are relative to the working directory, not the config file.
#[derive(Debug, clap::Args)]
pub struct Overrides {
    /// Git repository to make the worktree from.
    #[arg(short, long)]
    pub source: Option<PathBuf>,

    /// Path where the new worktree is created.
    #[arg(short, long)]
    pub destination: Option<PathBuf>,

    /// Branch to check out in the worktree.
    #[arg(short, long)]
    pub branch: Option<String>,

    /// Commit-ish the new branch starts from.
    #[arg(short = 'p', long)]
    pub start_point: Option<String>,

    /// Directory copied into the worktree afterwards, under its own name.
    /// Repeat the flag for more than one. Replaces the whole `copy_from` list
    /// in the config.
    #[arg(short = 'f', long = "copy-from", value_name = "DIR")]
    pub copy_from: Vec<PathBuf>,

    /// Path inside the worktree to delete, relative to its root. Repeat the
    /// flag for more than one. Replaces the whole `delete` list in the config.
    #[arg(short = 'x', long = "delete", value_name = "PATH")]
    pub delete: Vec<PathBuf>,

    /// Same as `--copy-from`, but applied after the deletes, so what it brings
    /// in survives them. Replaces the whole `copy_from_after_delete` list.
    #[arg(short = 'a', long = "copy-from-after-delete", value_name = "PATH")]
    pub copy_from_after_delete: Vec<PathBuf>,

    /// Shell command to run in the worktree once everything else has worked.
    /// Repeat the flag for more than one, they run in order. Replaces the whole
    /// `commands` list in the config.
    #[arg(short = 'e', long = "command", value_name = "COMMAND")]
    pub commands: Vec<String>,
}

/// A whole `config.toml`, of which this tool reads one table.
///
/// Every other `[binary]` table is ignored rather than rejected: one file
/// describes the whole run, and each tool only knows its own share of it.
#[derive(Debug, Deserialize)]
struct Document {
    #[serde(default)]
    worktree: Option<Config>,
}

/// Contents of the `[worktree]` table.
///
/// Nothing here is inherited from `[global]`. This tool runs before there is a
/// plan to name or a workspace to label, so it shares none of those fields.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Path to the existing git repository to create the worktree from.
    pub source: PathBuf,

    /// Path where the new worktree should be created.
    pub destination: PathBuf,

    /// Branch to check out in the worktree. Defaults to the destination
    /// directory name, created as a new branch.
    #[serde(default)]
    pub branch: Option<String>,

    /// Commit-ish the new branch starts from (e.g. `main`, a tag, a SHA).
    #[serde(default)]
    pub start_point: Option<String>,

    /// Directories copied into the worktree once it exists, each under its
    /// own name.
    #[serde(default)]
    pub copy_from: Vec<PathBuf>,

    /// Paths inside the worktree to delete, relative to its root.
    #[serde(default)]
    pub delete: Vec<PathBuf>,

    /// Same as `copy_from`, but applied after `delete`, so what it brings in
    /// survives the deletes.
    #[serde(default)]
    pub copy_from_after_delete: Vec<PathBuf>,

    /// Files copied to a path you name rather than under their own name.
    ///
    /// Applied with `copy_from_after_delete`, so what they bring in survives
    /// the deletes too.
    #[serde(default)]
    pub copy_to: Vec<CopyTo>,

    /// Shell commands to run in the worktree once every step above has
    /// succeeded.
    #[serde(default)]
    pub commands: Vec<String>,

    /// What a relative `copy_from` entry is measured from. Entries stay as
    /// written so their folders can be mirrored into the worktree, so the
    /// folder they are relative to has to be carried alongside them.
    #[serde(skip, default)]
    pub copy_base: PathBuf,

    /// The same, for `copy_from_after_delete`. Kept apart from `copy_base`
    /// because either list can come from the command line on its own, and only
    /// that list's base moves to the working directory.
    #[serde(skip, default)]
    pub copy_after_base: PathBuf,
}

impl Config {
    pub fn load(path: &Path) -> WorktreeResult<Self> {
        let text = std::fs::read_to_string(path)
            .map_err(|source| WorktreeError::config_read(path, source))?;

        let document: Document =
            toml::from_str(&text).map_err(|source| WorktreeError::config_parse(path, source))?;

        let mut config = document
            .worktree
            .ok_or_else(|| WorktreeError::config_section(path, SECTION))?;

        // Relative paths are relative to the config file, not the working directory.
        let base = path.parent().unwrap_or(Path::new("."));
        config.source = base.join(&config.source);
        config.destination = base.join(&config.destination);
        // Copy entries are deliberately left as written; see `copy_base`.
        config.copy_base = base.to_path_buf();
        config.copy_after_base = base.to_path_buf();

        // `copy_to` names both sides, so neither needs the mirroring the lists
        // above rely on: `from` is read from beside this file, `to` is a place
        // in the worktree.
        for entry in &mut config.copy_to {
            entry.from = base.join(&entry.from);
        }

        Ok(config)
    }

    /// Replace any field the user set on the command line.
    pub fn apply(&mut self, overrides: Overrides) {
        if let Some(source) = overrides.source {
            self.source = source;
        }

        if let Some(destination) = overrides.destination {
            self.destination = destination;
        }

        if overrides.branch.is_some() {
            self.branch = overrides.branch;
        }

        if overrides.start_point.is_some() {
            self.start_point = overrides.start_point;
        }

        // An empty list means the flag was not given, so the config's list stands.
        if !overrides.copy_from.is_empty() {
            self.copy_from = overrides.copy_from;

            // Flags are typed at a shell, so they are measured from where the
            // user is standing, not from the config file.
            self.copy_base = PathBuf::from(".");
        }

        if !overrides.delete.is_empty() {
            self.delete = overrides.delete;
        }

        if !overrides.copy_from_after_delete.is_empty() {
            self.copy_from_after_delete = overrides.copy_from_after_delete;
            self.copy_after_base = PathBuf::from(".");
        }

        if !overrides.commands.is_empty() {
            self.commands = overrides.commands;
        }
    }
}
