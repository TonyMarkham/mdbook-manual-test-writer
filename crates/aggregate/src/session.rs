use crate::{
    config::{AGGREGATE_FILE_NAME, Config, RESPONSE_FILE_NAME},
    error::{AggregateError as Error, AggregateResult as Result},
};

use common::{passes::Pass, prompt::without_lines_holding};
use herdr::Placement;
use std::{ffi::OsString, path::Path};

/// Placeholders the prompt template is built out of.
const PASS: &str = "<pass>";
const REPORTS: &str = "<reports>";
const HISTORY: &str = "<history>";
const OUTPUT: &str = "<output-path>";
const DIFF: &str = "<diff-path>";
const WORKTREE: &str = "<worktree-path>";
const PLAN: &str = "<plan-path>";
const CONVERGENCE: &str = "<convergence-passes>";

/// Claude's own flag for skipping every permission check.
const SKIP_PERMISSIONS: &str = "--dangerously-skip-permissions";

/// Where the aggregator ended up.
#[derive(Debug)]
pub struct Placed {
    pub workspace_id: String,
    pub terminal_id: String,
}

/// Start the aggregator on `current`, with `earlier` as its history.
pub fn start(
    config: &Config,
    worktree: &Path,
    current: &Pass,
    earlier: &[&Pass],
    output: &Path,
    diff: Option<&Path>,
) -> Result<Placed> {
    let template = std::fs::read_to_string(&config.prompt)
        .map_err(|error| Error::prompt_read(&config.prompt, error))?;

    if template.trim().is_empty() {
        return Err(Error::prompt_empty(&config.prompt));
    }

    // Without these two it cannot know what to read or where to put the answer.
    for required in [REPORTS, OUTPUT] {
        if !template.contains(required) {
            return Err(Error::placeholder_missing(&config.prompt, required));
        }
    }

    let prompt = fill_in(config, &template, worktree, current, earlier, output, diff);

    let mut argv: Vec<OsString> = vec![OsString::from(config.program_name())];

    if config.dangerously_approve() {
        argv.push(OsString::from(SKIP_PERMISSIONS));
    }

    argv.extend(config.args.iter().map(OsString::from));

    let label = config.workspace_label(worktree);
    let workspace = herdr::open_workspace(worktree, &label, true)?;

    let name = match herdr::free_names(&[format!("aggregate-{:03}", current.index)], &workspace.id)
    {
        Ok(names) => names.into_iter().next().unwrap_or_default(),
        Err(error) => {
            herdr::close(&workspace.id);
            return Err(error.into());
        }
    };

    let terminal_id = match herdr::start_agent(
        worktree,
        &workspace.root_pane_id,
        &name,
        &argv,
        Placement::focused(),
    ) {
        Ok(terminal_id) => terminal_id,
        Err(error) => {
            herdr::close(&workspace.id);
            return Err(error.into());
        }
    };

    // The pane is verified ready. Only now does it get its opening prompt,
    // and a prompt that dies here takes the workspace with it.
    if let Err(error) = herdr::prompt_agent(&name, prompt.trim()) {
        herdr::close(&workspace.id);
        return Err(error.into());
    }

    Ok(Placed {
        workspace_id: workspace.id,
        terminal_id,
    })
}

/// Build the aggregator's prompt from the template.
fn fill_in(
    config: &Config,
    template: &str,
    worktree: &Path,
    current: &Pass,
    earlier: &[&Pass],
    output: &Path,
    diff: Option<&Path>,
) -> String {
    let reports = current
        .reports
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");

    // Earlier passes are listed by directory, with a note of which of the two
    // documents that matter are actually there.
    //
    // The per-lens reports are not named: the aggregator works from what a pass
    // concluded, not from re-reading its raw material. Its own earlier
    // `aggregate.md` holds the unresolved count and how contradictions were
    // settled; `response.md` holds what the implementer accepted and what it
    // disputed on evidence. A directory listing alone leaves it guessing which
    // exist, and a pass that was cancelled has neither.
    //
    // The heading is built in rather than left in the template, so a first pass
    // drops the whole thing. A bare `Earlier passes:` with nothing under it reads
    // as a question the aggregator cannot answer.
    let history = if earlier.is_empty() {
        String::new()
    } else {
        let listed = earlier
            .iter()
            .map(|pass| {
                let mut held = Vec::new();

                if pass.directory.join(AGGREGATE_FILE_NAME).is_file() {
                    held.push(AGGREGATE_FILE_NAME);
                }

                if pass.directory.join(RESPONSE_FILE_NAME).is_file() {
                    held.push(RESPONSE_FILE_NAME);
                }

                let held = if held.is_empty() {
                    "no aggregate, no response".to_owned()
                } else {
                    held.join(", ")
                };

                format!(
                    "  {:03}: {} ({} report(s); {held})",
                    pass.index,
                    pass.directory.display(),
                    pass.reports.len()
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        format!("Earlier passes:\n{listed}")
    };

    let filled = template
        .replace(PASS, &format!("{:03}", current.index))
        .replace(REPORTS, &reports)
        .replace(OUTPUT, &output.to_string_lossy())
        .replace(WORKTREE, &worktree.to_string_lossy())
        .replace(CONVERGENCE, &config.convergence_passes.to_string());

    let filled = match diff {
        Some(diff) => filled.replace(DIFF, &diff.to_string_lossy()),
        None => without_lines_holding(&filled, DIFF),
    };

    let filled = match &config.target_plan {
        Some(plan) => filled.replace(PLAN, &plan.to_string_lossy()),
        None => without_lines_holding(&filled, PLAN),
    };

    if history.is_empty() {
        without_lines_holding(&filled, HISTORY)
    } else {
        filled.replace(HISTORY, &history)
    }
}
