use crate::{
    error::{WorktreeError as Error, WorktreeResult as Result},
    paths::is_contained,
};

use std::{fs, path::Path};

/// Delete each of `paths` from inside `root`.
///
/// Paths are relative to `root`. A path that is already absent is left alone,
/// so a config listing something the copy step did not produce is not an error.
/// Directories are removed with everything under them.
pub fn paths(root: &Path, paths: &[impl AsRef<Path>]) -> Result<()> {
    for path in paths {
        let path = path.as_ref();

        // Deleting is destructive, so refuse anything that could reach outside
        // the worktree: absolute paths, and any `..` climbing past the root.
        if !is_contained(path) {
            return Err(Error::delete_path_escapes(path));
        }

        let target = root.join(path);

        // `symlink_metadata` so a symlink is judged as itself, not its target;
        // deleting the link should never follow through to what it points at.
        let metadata = match fs::symlink_metadata(&target) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(Error::delete_failed(&target, error)),
        };

        let outcome = if metadata.is_dir() {
            fs::remove_dir_all(&target)
        } else {
            fs::remove_file(&target)
        };

        outcome.map_err(|error| Error::delete_failed(&target, error))?;
    }

    Ok(())
}
