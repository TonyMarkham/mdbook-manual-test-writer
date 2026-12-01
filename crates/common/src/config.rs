use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Values in a config file's `[global]` table.
///
/// Every field here also exists on more than one of the `[binary]` sections. A
/// section that leaves one unset takes the value from here, so moving the run
/// to a new plan edits one line rather than five.
///
/// Not every tool has a field for every value: `worktree` has no notion of a
/// target plan. Each tool inherits the ones it has and ignores the rest.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Global {
    /// Start of every workspace name, with each tool's `label_suffix` after it.
    #[serde(default)]
    pub label_stub: Option<String>,

    /// Plan the whole run is working from.
    #[serde(default)]
    pub target_plan: Option<PathBuf>,

    /// Docs listed in place of `<reference-docs>` in a prompt.
    #[serde(default)]
    pub reference_docs: Vec<PathBuf>,

    /// Where the reviews are written, relative to the worktree root.
    #[serde(default)]
    pub reports: Option<PathBuf>,

    /// Whether sessions skip every permission check.
    ///
    /// An `Option` rather than a `bool` so a section can tell "unset, so take
    /// the global answer" from "set to false, and that is the answer".
    #[serde(default)]
    pub dangerously_approve: Option<bool>,
}

/// The one field of the `[worktree]` table the other tools care about.
///
/// Deliberately not `deny_unknown_fields`: the rest of that table belongs to the
/// `worktree` tool, and this must keep reading it as those settings come and go.
#[derive(Debug, Default, Deserialize)]
pub struct Worktree {
    /// Where `worktree` was told to put the prepared worktree.
    #[serde(default)]
    pub destination: Option<PathBuf>,
}

/// Just enough of a config file to find the worktree it describes.
#[derive(Debug, Default, Deserialize)]
struct Located {
    #[serde(default)]
    worktree: Worktree,
}

/// `[worktree].destination` from the config file at `path`.
///
/// A missing or unparsable file is not an error. It only means the caller cannot
/// point itself at a worktree yet, so it falls back to whatever it would have
/// done without one, and the real read reports the problem properly.
pub fn destination(path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(path).ok()?;
    let located: Located = toml::from_str(&text).ok()?;
    let destination = located.worktree.destination?;

    // Written relative to the config file, same as the `worktree` tool reads it.
    let base = path.parent().unwrap_or(Path::new("."));

    Some(base.join(destination))
}

/// Name for a tool's herdr workspace.
///
/// An explicit `label` is the whole answer. Otherwise the name is built from a
/// stub and the tool's own suffix, so one `label_stub` names every workspace in
/// a run and they still sort apart in the sidebar. With no stub set the
/// worktree's own directory name stands in for it.
///
/// A missing or blank suffix leaves the stub alone, which is how the tool that
/// runs first gets the bare name.
pub fn workspace_label(
    label: Option<&str>,
    stub: Option<&str>,
    suffix: Option<&str>,
    worktree: &Path,
) -> String {
    if let Some(label) = label {
        return label.to_owned();
    }

    let stub = stub.map(ToOwned::to_owned).unwrap_or_else(|| {
        worktree
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| worktree.to_string_lossy().into_owned())
    });

    match suffix.map(str::trim).filter(|suffix| !suffix.is_empty()) {
        Some(suffix) => format!("{stub} {suffix}"),
        None => stub,
    }
}
