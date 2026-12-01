//! Talking to a running `herdr` server through its command line.
//!
//! Every call shells out to `herdr` and reads the JSON it replies with. That is
//! the whole point of using herdr here: the socket API is scriptable, so nothing
//! in this crate has to drive a terminal.

mod direction;
mod error;
mod placement;
mod split;

// ---------------------------------------------------------------------------------------------- //

pub use crate::{
    direction::Direction,
    error::{Error, Result},
    placement::Placement,
    split::Split,
};

// ---------------------------------------------------------------------------------------------- //

use std::{collections::HashSet, ffi::OsStr, path::Path, process::Command};

const HERDR: &str = "herdr";

/// Longest wait for a freshly started agent to become ready for input.
const READINESS_TIMEOUT_MS: &str = "60000";

/// Longest wait for a prompted agent to prove the prompt was received.
///
/// Generous on purpose. A false "lost prompt" aborts the whole stage and
/// closes the workspace, so an agent that is slow to acknowledge is cheaper
/// to wait for than to fail.
const RECEIPT_TIMEOUT_MS: &str = "30000";

/// A workspace the server is holding open.
#[derive(Debug, Clone)]
pub struct Workspace {
    pub id: String,
    pub label: String,
}

/// A newly opened workspace and the shell pane created with it.
#[derive(Debug, Clone)]
pub struct OpenedWorkspace {
    pub id: String,
    pub root_pane_id: String,
}

/// Every workspace the server currently has.
pub fn workspaces() -> Result<Vec<Workspace>> {
    let listed = run(&[OsStr::new("workspace"), OsStr::new("list")])?;

    Ok(listed
        .get("result")
        .and_then(|result| result.get("workspaces"))
        .and_then(serde_json::Value::as_array)
        .map(|workspaces| {
            workspaces
                .iter()
                .filter_map(|workspace| {
                    Some(Workspace {
                        id: workspace.get("workspace_id")?.as_str()?.to_owned(),
                        label: workspace
                            .get("label")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Open a workspace rooted at `directory`, and return it with its initial pane.
pub fn open_workspace(directory: &Path, label: &str, focus: bool) -> Result<OpenedWorkspace> {
    let created = run(&[
        OsStr::new("workspace"),
        OsStr::new("create"),
        OsStr::new("--cwd"),
        directory.as_os_str(),
        OsStr::new("--label"),
        OsStr::new(label),
        OsStr::new(if focus { "--focus" } else { "--no-focus" }),
    ])?;

    Ok(OpenedWorkspace {
        id: field(&created, &["result", "workspace", "workspace_id"])?,
        root_pane_id: field(&created, &["result", "root_pane", "pane_id"])?,
    })
}

/// Start `argv` as a named agent in the pane `pane_id`, or in a split from it.
///
/// `placement.split` says which: `None` takes `pane_id` as it is, and a split
/// opens a new pane off `pane_id` in the direction and ratio it names.
///
/// No opening prompt is involved here: the agent is started bare and held
/// until herdr reports a ready state, which is what makes the pane
/// trustworthy to type into later. Keep the returned pane id, and pipe the
/// opening prompt afterwards with [`prompt_agent`], by name.
///
/// # Errors
///
/// Fails when `argv` is empty, when herdr cannot be run or refuses the split,
/// the start or the wait, and when a reply has no pane id where one belongs.
pub fn start_agent<S: AsRef<OsStr>>(
    directory: &Path,
    pane_id: &str,
    name: &str,
    argv: &[S],
    placement: Placement,
) -> Result<String> {
    let (program, agent_arguments) = argv.split_first().ok_or_else(|| {
        Error::unreadable_reply(HERDR.to_owned(), "empty agent command".to_owned())
    })?;

    let pane_id = if let Some(split) = placement.split {
        let ratio = split.ratio.to_string();

        let reply = run(&[
            OsStr::new("pane"),
            OsStr::new("split"),
            OsStr::new("--pane"),
            OsStr::new(pane_id),
            OsStr::new("--direction"),
            OsStr::new(split.direction.as_str()),
            OsStr::new("--ratio"),
            OsStr::new(&ratio),
            OsStr::new("--cwd"),
            directory.as_os_str(),
            OsStr::new(if placement.focus {
                "--focus"
            } else {
                "--no-focus"
            }),
        ])?;
        field(&reply, &["result", "pane", "pane_id"])?
    } else {
        pane_id.to_owned()
    };

    let mut arguments: Vec<&OsStr> = vec![
        OsStr::new("agent"),
        OsStr::new("start"),
        OsStr::new(name),
        OsStr::new("--kind"),
        program.as_ref(),
        OsStr::new("--pane"),
        OsStr::new(&pane_id),
        // A start that gives up its wait leaves an agent herdr cannot name.
        OsStr::new("--timeout"),
        OsStr::new(READINESS_TIMEOUT_MS),
    ];

    arguments.push(OsStr::new("--"));
    arguments.extend(agent_arguments.iter().map(AsRef::as_ref));

    run(&arguments)?;

    // `agent start` returns when the TUI is recognisable, which is not the
    // same as the agent reading input. Waiting for a ready state turns that
    // impression into a settled fact. `done` is the same ready state for a
    // tab nobody focused.
    run(&[
        OsStr::new("agent"),
        OsStr::new("wait"),
        OsStr::new(name),
        OsStr::new("--until"),
        OsStr::new("idle"),
        OsStr::new("--until"),
        OsStr::new("done"),
        OsStr::new("--timeout"),
        OsStr::new(READINESS_TIMEOUT_MS),
    ])?;

    Ok(pane_id)
}

/// Pipe the opening prompt to a verified agent.
///
/// The prompt is typed into the agent's own interface — line breaks included —
/// now that a ready state has confirmed the pane is listening, and a receipt
/// wait proves the agent took it: an agent that was just ready can only reach
/// working or blocked by consuming new input, so a timeout here means the text
/// was lost, and the caller finds out instead of watching an empty pane.
pub fn prompt_agent(name: &str, prompt: &str) -> Result<()> {
    run(&[
        OsStr::new("agent"),
        OsStr::new("prompt"),
        OsStr::new(name),
        OsStr::new(prompt),
    ])?;

    wait_for_receipt(name).map_err(|_| Error::prompt_lost(name.to_owned()))
}

/// Wait for an agent to prove a prompt it was given was actually consumed.
///
/// An agent that was ready can only reach working or blocked by acting on new
/// input, so reaching neither in time means the text never landed.
fn wait_for_receipt(name: &str) -> Result<()> {
    run(&[
        OsStr::new("agent"),
        OsStr::new("wait"),
        OsStr::new(name),
        OsStr::new("--until"),
        OsStr::new("working"),
        OsStr::new("--until"),
        OsStr::new("blocked"),
        OsStr::new("--timeout"),
        OsStr::new(RECEIPT_TIMEOUT_MS),
    ])
    .map(|_| ())
}
/// Names herdr will accept, given the ones already in use.
///
/// Agent names are server-wide targets for `herdr agent send` and friends, so no
/// two can match. A name already taken gets `suffix` appended; pass something
/// unique, such as the id of the workspace being filled.
pub fn free_names(wanted: &[String], suffix: &str) -> Result<Vec<String>> {
    let listed = run(&[OsStr::new("agent"), OsStr::new("list")])?;

    let mut taken: HashSet<String> = listed
        .get("result")
        .and_then(|result| result.get("agents"))
        .and_then(serde_json::Value::as_array)
        .map(|agents| {
            agents
                .iter()
                .filter_map(|agent| agent.get("name"))
                .filter_map(serde_json::Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();

    Ok(wanted
        .iter()
        .map(|wanted| {
            let name = agent_name(wanted, "");
            let free = if taken.contains(&name) {
                agent_name(wanted, suffix)
            } else {
                name
            };
            taken.insert(free.clone());
            free
        })
        .collect())
}

/// Turn a display label into the deliberately narrower name accepted by `agent start`.
fn agent_name(label: &str, suffix: &str) -> String {
    let mut base: String = label
        .chars()
        .filter_map(|character| {
            let character = character.to_ascii_lowercase();
            character
                .is_ascii_alphanumeric()
                .then_some(character)
                .or_else(|| matches!(character, '-' | '_').then_some(character))
        })
        .collect();

    if !base.starts_with(|character: char| character.is_ascii_lowercase()) {
        base.insert_str(0, "agent-");
    }

    let suffix = suffix.to_ascii_lowercase();
    let suffix_length = usize::from(!suffix.is_empty()) * (suffix.len() + 1);
    base.truncate(32usize.saturating_sub(suffix_length));

    if suffix.is_empty() {
        base
    } else {
        format!("{base}-{suffix}")
    }
}

/// Close a workspace and everything in it, reporting whether it worked.
pub fn close_workspace(workspace_id: &str) -> Result<()> {
    run(&[
        OsStr::new("workspace"),
        OsStr::new("close"),
        OsStr::new(workspace_id),
    ])?;

    Ok(())
}

/// Best-effort tidy-up, for unwinding a workspace that was opened and then could
/// not be filled.
///
/// Whatever went wrong before this is the real error, so a failure to close on
/// top of it is not worth reporting.
pub fn close(workspace_id: &str) {
    let _ = close_workspace(workspace_id);
}

/// Run one herdr subcommand and hand back the JSON it replied with.
fn run(arguments: &[&OsStr]) -> Result<serde_json::Value> {
    let mut command = Command::new(HERDR);
    command.args(arguments);

    let output = command
        .output()
        .map_err(|error| Error::not_runnable(describe(&command), error))?;

    if !output.status.success() {
        // herdr explains refusals on stderr, and that explanation is the whole
        // value of the error: "no server running", "unknown workspace", and so on.
        return Err(Error::failed(
            describe(&command),
            first_line(&output.stderr),
            output.status,
        ));
    }

    serde_json::from_slice(&output.stdout)
        .map_err(|error| Error::unreadable_reply(describe(&command), error.to_string()))
}

/// Pull a string out of a reply, naming the path that was missing when it is not there.
fn field(reply: &serde_json::Value, path: &[&str]) -> Result<String> {
    let mut current = reply;

    for key in path {
        current = current.get(key).ok_or_else(|| {
            Error::unreadable_reply(
                HERDR.to_owned(),
                format!("no `{}` in reply", path.join(".")),
            )
        })?;
    }

    current.as_str().map(ToOwned::to_owned).ok_or_else(|| {
        Error::unreadable_reply(
            HERDR.to_owned(),
            format!("`{}` is not text", path.join(".")),
        )
    })
}

/// First non-blank line of captured output, for a one-line error message.
fn first_line(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("no explanation given")
        .to_owned()
}

/// Render a command as a readable command line, for error messages.
fn describe(command: &Command) -> String {
    let mut rendered = command.get_program().to_string_lossy().into_owned();

    for argument in command.get_args() {
        rendered.push(' ');
        rendered.push_str(&argument.to_string_lossy());
    }

    rendered
}
