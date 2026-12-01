use crate::{
    config::Config,
    error::{ImplementError as Error, ImplementResult as Result},
};

use common::prompt::without_lines_holding;
use herdr::Placement;
use std::ffi::OsString;

/// Where the session ended up, for telling the user afterwards.
#[derive(Debug)]
pub struct Placed {
    pub workspace_id: String,
    pub terminal_id: String,
}

/// What `target_plan` stands in for inside the prompt file.
const PLAN_PLACEHOLDER: &str = "<plan-path>";

/// What `reference_docs` stands in for inside the prompt file.
const DOCS_PLACEHOLDER: &str = "<reference-docs>";

/// Claude's own flag for skipping every permission check.
///
/// Placed before the configured `args` so an explicit `--permission-mode` there
/// still comes after it and wins.
const SKIP_PERMISSIONS: &str = "--dangerously-skip-permissions";

/// Start the session described by `config` in a herdr workspace of its own.
///
/// This returns once the session is running. It belongs to the herdr server
/// from then on, which is what lets several of these run side by side.
pub fn start(config: &Config) -> Result<Placed> {
    let prompt = std::fs::read_to_string(&config.prompt)
        .map_err(|error| Error::prompt_read(&config.prompt, error))?;

    // A blank prompt would open a session with nothing said, which looks like
    // the tool worked while leaving the user to retype the whole thing.
    if prompt.trim().is_empty() {
        return Err(Error::prompt_empty(&config.prompt));
    }

    let prompt = fill_in_plan(config, &prompt)?;
    let prompt = fill_in_reference_docs(config, &prompt)?;

    let directory = config
        .working_directory()
        .canonicalize()
        .map_err(|error| Error::directory_not_found(config.working_directory(), error))?;

    // Builds the native startup arguments. Herdr submits the opening message
    // after the interactive agent is ready, rather than shell-encoding it here.
    let mut argv: Vec<OsString> = vec![OsString::from(config.program_name())];

    if config.dangerously_approve() {
        argv.push(OsString::from(SKIP_PERMISSIONS));
    }

    argv.extend(config.args.iter().map(OsString::from));

    let label = config.workspace_label(&directory);
    let workspace = herdr::open_workspace(&directory, &label, true)?;

    // Agent names are server-wide, so the label alone can collide with an
    // earlier run. The new workspace's id is unique and settles it.
    let name = match herdr::free_names(&[label], &workspace.id) {
        Ok(names) => names.into_iter().next().unwrap_or_default(),
        Err(error) => {
            herdr::close(&workspace.id);
            return Err(error.into());
        }
    };

    let terminal_id = match herdr::start_agent(
        &directory,
        &workspace.root_pane_id,
        &name,
        &argv,
        Placement::focused(),
    ) {
        Ok(terminal_id) => terminal_id,
        Err(error) => {
            // The workspace exists by now. Leaving it behind would litter the
            // sidebar with empty workspaces every time a start went wrong.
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

/// Put the target plan in place of the placeholder, in memory only.
///
/// The prompt file is a template the user keeps; writing the chosen plan back
/// into it would spend that template after a single run.
fn fill_in_plan(config: &Config, prompt: &str) -> Result<String> {
    let Some(target_plan) = &config.target_plan else {
        return Ok(prompt.to_owned());
    };

    // Naming a plan that lands nowhere would start a session asking for
    // `<plan-path>` itself, so say it here rather than let the session ask.
    if !prompt.contains(PLAN_PLACEHOLDER) {
        return Err(Error::placeholder_missing(&config.prompt, PLAN_PLACEHOLDER));
    }

    Ok(prompt.replace(PLAN_PLACEHOLDER, &target_plan.to_string_lossy()))
}

/// List the reference docs in place of their placeholder, in memory only.
///
/// With no docs configured, the whole line holding the placeholder is dropped.
/// Replacing it with nothing would leave its label behind — a bare
/// `Reference Docs:` reads as a question the session cannot answer.
fn fill_in_reference_docs(config: &Config, prompt: &str) -> Result<String> {
    if config.reference_docs.is_empty() {
        return Ok(without_lines_holding(prompt, DOCS_PLACEHOLDER));
    }

    if !prompt.contains(DOCS_PLACEHOLDER) {
        return Err(Error::placeholder_missing(&config.prompt, DOCS_PLACEHOLDER));
    }

    let listed = config
        .reference_docs
        .iter()
        .map(|doc| doc.to_string_lossy())
        .collect::<Vec<_>>()
        .join(", ");

    Ok(prompt.replace(DOCS_PLACEHOLDER, &listed))
}
