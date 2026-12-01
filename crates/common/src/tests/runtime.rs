use crate::runtime::{Error, FILE_NAME, active_config};

use std::path::{Path, PathBuf};

/// This repository's root, relative to the `common` crate's manifest directory.
const REPOSITORY_ROOT: &str = "../..";

/// The config the shipped runtime file puts in effect, relative to the
/// repository root.
const SHIPPED_CONFIG: &str = "settings/claude/config.toml";

/// Every binary that reads the runtime file, by crate directory.
const BINARIES: [&str; 6] = [
    "address",
    "aggregate",
    "implement",
    "review",
    "worktree",
    "write",
];

/// What starts the line declaring a binary's runtime file path, up to the
/// opening quote of its literal.
const RUNTIME_PATH_DECLARATION: &str = "const RUNTIME_TOML_FILE_PATH: &str = \"";

/// A runtime file naming the dropped `opencode` layer, with its table.
const OPENCODE_WITH_TABLE: &str =
    "active = \"opencode\"\n\n[opencode]\n\nconfig = \"config.toml\"\n";

/// A runtime file naming the dropped `opencode` layer, without its table.
const OPENCODE_WITHOUT_TABLE: &str = "active = \"opencode\"\n";

/// The repository root, found from `CARGO_MANIFEST_DIR`.
fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(REPOSITORY_ROOT)
}

/// The literal a binary's `main.rs` gives `RUNTIME_TOML_FILE_PATH`.
fn runtime_path_literal(binary: &str) -> Result<String, String> {
    let path = repository_root().join(format!("crates/{binary}/src/main.rs"));

    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;

    text.lines()
        .find_map(|line| line.trim().strip_prefix(RUNTIME_PATH_DECLARATION))
        .and_then(|rest| rest.split('"').next())
        .map(ToOwned::to_owned)
        .ok_or(format!(
            "{} declares no RUNTIME_TOML_FILE_PATH",
            path.display()
        ))
}

/// Writes `text` as a runtime file in a directory of its own under the system
/// temp directory, resolves it, and removes the directory again.
fn resolve_written(name: &str, text: &str) -> Result<crate::runtime::Result<PathBuf>, String> {
    let directory =
        std::env::temp_dir().join(format!("mdbook-runtime-test-{}-{name}", std::process::id()));

    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;

    let file = directory.join(FILE_NAME);
    let written = std::fs::write(&file, text)
        .map_err(|error| format!("cannot write {}: {error}", file.display()));

    let resolved = written.map(|()| active_config(&file));

    std::fs::remove_dir_all(&directory)
        .map_err(|error| format!("cannot remove {}: {error}", directory.display()))?;

    resolved
}

#[test]
fn given_the_repository_root_when_looking_for_the_runtime_file_then_it_is_there_by_file_name()
-> Result<(), String> {
    // given
    let path = repository_root().join(FILE_NAME);

    // when
    let present = path.is_file();

    // then
    match present {
        true => Ok(()),
        false => Err(format!("no runtime file at {}", path.display())),
    }
}

#[test]
fn given_the_shipped_runtime_file_when_resolving_it_then_it_names_the_shipped_claude_config()
-> Result<(), String> {
    // given
    let root = repository_root();

    // when
    let config = active_config(&root.join(FILE_NAME)).map_err(|error| error.to_string())?;

    // then
    let wanted = root.join(SHIPPED_CONFIG);

    if config != wanted {
        return Err(format!(
            "resolves to {}, not {}",
            config.display(),
            wanted.display()
        ));
    }

    match config.is_file() {
        true => Ok(()),
        false => Err(format!("{} is not a file", config.display())),
    }
}

#[test]
fn given_every_binary_when_reading_its_runtime_file_path_then_it_names_the_runtime_file()
-> Result<(), String> {
    for binary in BINARIES {
        // given
        let literal = runtime_path_literal(binary)?;

        // when
        let file_name = Path::new(&literal).file_name();

        // then
        if file_name != Some(FILE_NAME.as_ref()) {
            return Err(format!(
                "`{binary}` reads `{literal}`, not a file named `{FILE_NAME}`"
            ));
        }
    }

    Ok(())
}

#[test]
fn given_an_opencode_table_when_resolving_then_the_runtime_file_is_rejected() -> Result<(), String>
{
    // given
    let text = OPENCODE_WITH_TABLE;

    // when
    let resolved = resolve_written("opencode-with-table", text)?;

    // then
    match resolved {
        Err(Error::Parse { .. }) => Ok(()),
        other => Err(format!("expected a parse error, got {other:?}")),
    }
}

#[test]
fn given_active_opencode_without_a_table_when_resolving_then_there_is_no_profile()
-> Result<(), String> {
    // given
    let text = OPENCODE_WITHOUT_TABLE;

    // when
    let resolved = resolve_written("opencode-without-table", text)?;

    // then
    match resolved {
        Err(Error::NoProfile { profile, .. }) if profile == "opencode" => Ok(()),
        other => Err(format!("expected no `opencode` profile, got {other:?}")),
    }
}
