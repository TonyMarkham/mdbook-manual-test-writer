use crate::{
    config::Config,
    diff::Baseline,
    error::{ReviewError as Error, ReviewResult as Result},
    grid::grid,
};

use common::prompt::without_lines_holding;
use herdr::Placement;
use std::{ffi::OsString, path::Path};

/// One reviewer, running.
#[derive(Debug)]
pub struct Started {
    pub lens: String,
    pub terminal_id: String,
}

/// A workspace with reviewers in it.
#[derive(Debug)]
pub struct Placed {
    pub workspace_id: String,
    pub started: Vec<Started>,
}

/// Placeholders the prompt template is built out of.
const LENS: &str = "<lens>";
const DIFF: &str = "<diff-path>";
const REPORT: &str = "<report-path>";
const WORKTREE: &str = "<worktree-path>";
const BASELINE: &str = "<baseline-tree>";
const PLAN: &str = "<plan-path>";
const DOCS: &str = "<reference-docs>";

/// Claude's own flag for skipping every permission check.
const SKIP_PERMISSIONS: &str = "--dangerously-skip-permissions";

/// Start one reviewer per lens, all on the same tree, in one workspace.
///
/// Every reviewer is fresh and sees only its own lens: the contract forbids one
/// from being shown another's findings, which is also why they can run at once.
///
/// Two passes, deliberately. All the panes are opened and their agents
/// verified ready first, and only then are the prompts piped in: a missing or
/// dead pane is found before any reviewer has burned a token, and no prompt
/// ever races a TUI that is still coming up.
pub fn start(
    config: &Config,
    worktree: &Path,
    baseline: &Baseline,
    reports: &Path,
    lenses: &[String],
) -> Result<Placed> {
    let template = std::fs::read_to_string(&config.prompt)
        .map_err(|error| Error::prompt_read(&config.prompt, error))?;

    if template.trim().is_empty() {
        return Err(Error::prompt_empty(&config.prompt));
    }

    // Every reviewer is told which lens it holds and where to put its report, so
    // a template without those two slots cannot produce a usable reviewer.
    for required in [LENS, REPORT] {
        if !template.contains(required) {
            return Err(Error::placeholder_missing(&config.prompt, required));
        }
    }

    // Worked out before the workspace opens, so a grid that cannot be laid out
    // leaves nothing to close.
    let cells = grid(lenses.len())?;

    let workspace = herdr::open_workspace(worktree, &config.workspace_label(worktree), true)?;

    let wanted: Vec<String> = lenses.iter().map(|lens| format!("review-{lens}")).collect();

    let names = match herdr::free_names(&wanted, &workspace.id) {
        Ok(names) => names,
        Err(error) => {
            herdr::close(&workspace.id);
            return Err(error.into());
        }
    };

    let mut argv: Vec<OsString> = vec![OsString::from(config.program_name())];

    if config.dangerously_approve() {
        argv.push(OsString::from(SKIP_PERMISSIONS));
    }

    argv.extend(config.args.iter().map(OsString::from));

    // First pass: every pane and agent, verified ready, no prompts yet. Panes
    // are made in grid order, which is not lens order, so each one is filed
    // under its lens as it comes up.
    let mut panes: Vec<Option<String>> = vec![None; lenses.len()];

    for cell in cells {
        // The pane to take, or to split from. The grid only ever splits a pane
        // it has already made, so a missing one is a bug in `grid`, and is
        // reported as an unfinished layout rather than trusted.
        let from = match cell.from {
            None => Some(workspace.root_pane_id.as_str()),
            Some(lens) => panes.get(lens).and_then(Option::as_deref),
        };

        let (Some(from), Some(name)) = (from, names.get(cell.lens)) else {
            herdr::close(&workspace.id);
            return Err(Error::layout_incomplete(cell.lens));
        };

        let placement = match cell.split {
            None => Placement::focused(),
            Some(split) => Placement::split_off(split.direction, split.ratio),
        };

        let pane_id = match herdr::start_agent(worktree, from, name, &argv, placement) {
            Ok(pane_id) => pane_id,
            Err(error) => {
                // Half a review pass is worse than none: some of the lenses
                // reads as coverage that was never agreed to.
                herdr::close(&workspace.id);
                return Err(error.into());
            }
        };

        let Some(slot) = panes.get_mut(cell.lens) else {
            herdr::close(&workspace.id);
            return Err(Error::layout_incomplete(cell.lens));
        };

        *slot = Some(pane_id);
    }

    let mut started = Vec::with_capacity(lenses.len());

    for (index, (lens, pane)) in lenses.iter().zip(panes).enumerate() {
        let Some(terminal_id) = pane else {
            herdr::close(&workspace.id);
            return Err(Error::layout_incomplete(index));
        };

        started.push(Started {
            lens: lens.clone(),
            terminal_id,
        });
    }

    // Second pass: the verified panes get their opening prompts. Each receipt
    // wait only has to see the reviewer start working, so the whole pass costs
    // seconds while the reviewers themselves run for minutes.
    for (index, lens) in lenses.iter().enumerate() {
        let report = reports.join(format!("{lens}.md"));
        let prompt = fill_in(config, &template, lens, baseline, worktree, &report);

        if let Err(error) = herdr::prompt_agent(&names[index], prompt.trim()) {
            herdr::close(&workspace.id);
            return Err(error.into());
        }
    }

    Ok(Placed {
        workspace_id: workspace.id,
        started,
    })
}

/// Build one reviewer's prompt from the template.
fn fill_in(
    config: &Config,
    template: &str,
    lens: &str,
    baseline: &Baseline,
    worktree: &Path,
    report: &Path,
) -> String {
    let docs = config
        .reference_docs
        .iter()
        .map(|doc| doc.to_string_lossy())
        .collect::<Vec<_>>()
        .join(", ");

    let plan = config
        .target_plan
        .as_ref()
        .map(|plan| plan.to_string_lossy().into_owned())
        .unwrap_or_default();

    let filled = template
        .replace(LENS, lens)
        .replace(DIFF, &baseline.diff_path.to_string_lossy())
        .replace(REPORT, &report.to_string_lossy())
        .replace(WORKTREE, &worktree.to_string_lossy())
        .replace(BASELINE, &baseline.tree);

    // An unset plan or empty doc list would otherwise leave a bare label behind,
    // which reads as a question the reviewer cannot answer.
    let filled = if plan.is_empty() {
        without_lines_holding(&filled, PLAN)
    } else {
        filled.replace(PLAN, &plan)
    };

    if docs.is_empty() {
        without_lines_holding(&filled, DOCS)
    } else {
        filled.replace(DOCS, &docs)
    }
}
