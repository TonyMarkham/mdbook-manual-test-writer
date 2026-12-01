use crate::{
    config::Config,
    error::{WriteError as Error, WriteResult as Result},
};

use common::prompt::without_lines_holding;
use herdr::Placement;
use std::{ffi::OsString, path::Path};

/// Placeholders the prompt template is built out of.
const PASS: &str = "<pass>";
const DIFF: &str = "<diff-path>";
const OUTPUT: &str = "<output-path>";
const WORKTREE: &str = "<worktree-path>";
const SOURCE: &str = "<source-path>";
const PLAN: &str = "<plan-path>";

/// Claude's own flag for skipping every permission check.
const SKIP_PERMISSIONS: &str = "--dangerously-skip-permissions";

/// Where the session ended up.
#[derive(Debug)]
pub struct Placed {
    pub workspace_id: String,
    pub terminal_id: String,
}

/// Start a session to write the plan for `pass`.
pub fn start(
    config: &Config,
    worktree: &Path,
    source: &Path,
    pass: u32,
    diff: &Path,
    output: &Path,
) -> Result<Placed> {
    let template = std::fs::read_to_string(&config.prompt)
        .map_err(|error| Error::prompt_read(&config.prompt, error))?;

    if template.trim().is_empty() {
        return Err(Error::prompt_empty(&config.prompt));
    }

    // Without these it has nothing to write from and nowhere to put the result.
    for required in [DIFF, OUTPUT] {
        if !template.contains(required) {
            return Err(Error::placeholder_missing(&config.prompt, required));
        }
    }

    let prompt = fill_in(config, &template, worktree, source, pass, diff, output);

    let mut argv: Vec<OsString> = vec![OsString::from(config.program_name())];

    if config.dangerously_approve() {
        argv.push(OsString::from(SKIP_PERMISSIONS));
    }

    argv.extend(config.args.iter().map(OsString::from));

    let label = config.workspace_label(worktree);
    let workspace = herdr::open_workspace(worktree, &label, true)?;

    let name = match herdr::free_names(&[format!("write-{pass:03}")], &workspace.id) {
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
/// The reports, the consolidated document and the response are deliberately not
/// offered. They record what was wrong on the way here; none of it is in the
/// settled tree, and the writer's job is to present what is settled.
fn fill_in(
    config: &Config,
    template: &str,
    worktree: &Path,
    source: &Path,
    pass: u32,
    diff: &Path,
    output: &Path,
) -> String {
    let filled = template
        .replace(PASS, &format!("{pass:03}"))
        .replace(DIFF, &diff.to_string_lossy())
        .replace(OUTPUT, &output.to_string_lossy())
        .replace(WORKTREE, &worktree.to_string_lossy())
        .replace(SOURCE, &source.to_string_lossy());

    match &config.target_plan {
        Some(plan) => filled.replace(PLAN, &plan.to_string_lossy()),
        None => without_lines_holding(&filled, PLAN),
    }
}
