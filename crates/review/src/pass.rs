use crate::error::{ReviewError as Error, ReviewResult as Result};

use std::path::{Path, PathBuf};

/// Width the pass number is padded to, so the directories sort in the order
/// they happened. Plain integers would put pass 10 before pass 2.
const WIDTH: usize = 3;

/// One numbered pass under the reports root.
#[derive(Debug)]
pub struct Pass {
    /// Which pass this is, counting from one.
    pub index: u32,

    /// Directory this pass writes into.
    pub directory: PathBuf,
}

/// Claim the next free pass directory under `root`.
///
/// Passes are kept rather than overwritten because a review loop is only
/// readable as a history: what the tree looked like each time, what each lens
/// said, and whether a finding came back. A single directory that the next run
/// overwrites answers none of that.
pub fn next(root: &Path) -> Result<Pass> {
    let index = highest(root) + 1;
    let directory = root.join(format!("{index:0WIDTH$}"));

    std::fs::create_dir_all(&directory).map_err(|error| Error::diff_write(&directory, error))?;

    Ok(Pass { index, directory })
}

/// The highest pass number already present, or zero when there are none.
///
/// A root that cannot be read is treated as empty: it usually means no review
/// has run here yet, and the create that follows reports the real problem if
/// there is one.
fn highest(root: &Path) -> u32 {
    let Ok(entries) = std::fs::read_dir(root) else {
        return 0;
    };

    entries
        .filter_map(std::result::Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
}
