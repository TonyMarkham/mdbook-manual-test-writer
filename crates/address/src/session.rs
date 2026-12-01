use crate::{
    config::Config,
    error::{AddressError as Error, AddressResult as Result},
};

use common::{passes::Pass, prompt::without_lines_holding};
use herdr::Placement;
use std::{ffi::OsString, path::Path};

/// Placeholders the prompt template is built out of.
const PASS: &str = "<pass>";
const FINDINGS: &str = "<findings-path>";
const RESPONSE: &str = "<response-path>";
const DIFF: &str = "<diff-path>";
const WORKTREE: &str = "<worktree-path>";
const PLAN: &str = "<plan-path>";
const DOCS: &str = "<reference-docs>";

/// Claude's own flag for skipping every permission check.
const SKIP_PERMISSIONS: &str = "--dangerously-skip-permissions";

/// Where the session ended up.
#[derive(Debug)]
pub struct Placed {
    pub workspace_id: String,
    pub terminal_id: String,
}

/// Start a session to answer the findings of `pass`.
pub fn start(
    config: &Config,
    worktree: &Path,
    pass: &Pass,
    findings: &Path,
    response: &Path,
    diff: Option<&Path>,
) -> Result<Placed> {
    let template = std::fs::read_to_string(&config.prompt)
        .map_err(|error| Error::prompt_read(&config.prompt, error))?;

    if template.trim().is_empty() {
        return Err(Error::prompt_empty(&config.prompt));
    }

    // Without these it cannot know what it is answering, or where the answer goes.
    for required in [FINDINGS, RESPONSE] {
        if !template.contains(required) {
            return Err(Error::placeholder_missing(&config.prompt, required));
        }
    }

    let prompt = fill_in(config, &template, worktree, pass, findings, response, diff);

    let mut argv: Vec<OsString> = vec![OsString::from(config.program_name())];

    if config.dangerously_approve() {
        argv.push(OsString::from(SKIP_PERMISSIONS));
    }

    argv.extend(config.args.iter().map(OsString::from));

    let label = config.workspace_label(worktree);
    let workspace = herdr::open_workspace(worktree, &label, true)?;

    let name = match herdr::free_names(&[format!("address-{:03}", pass.index)], &workspace.id) {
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

/// Build the session's prompt from the template.
///
/// The per-lens reports are deliberately not offered. They still hold the
/// duplicates the aggregator merged and the positions it arbitrated away, so an
/// agent reading them works from the raw material the consolidation exists to
/// replace, and re-opens contradictions that were settled.
fn fill_in(
    config: &Config,
    template: &str,
    worktree: &Path,
    pass: &Pass,
    findings: &Path,
    response: &Path,
    diff: Option<&Path>,
) -> String {
    let filled = template
        .replace(PASS, &format!("{:03}", pass.index))
        .replace(FINDINGS, &findings.to_string_lossy())
        .replace(RESPONSE, &response.to_string_lossy())
        .replace(WORKTREE, &worktree.to_string_lossy());

    let filled = match diff {
        Some(diff) => filled.replace(DIFF, &diff.to_string_lossy()),
        None => without_lines_holding(&filled, DIFF),
    };

    let filled = match &config.target_plan {
        Some(plan) => filled.replace(PLAN, &plan.to_string_lossy()),
        None => without_lines_holding(&filled, PLAN),
    };

    let docs = config
        .reference_docs
        .iter()
        .map(|doc| doc.to_string_lossy())
        .collect::<Vec<_>>()
        .join(", ");

    if docs.is_empty() {
        without_lines_holding(&filled, DOCS)
    } else {
        filled.replace(DOCS, &docs)
    }
}
