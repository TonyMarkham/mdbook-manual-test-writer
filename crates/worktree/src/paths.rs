use std::path::{Component, Path};

/// True when `path` is relative and never climbs above where it started.
///
/// Used to keep both the copy targets and the delete list inside the worktree:
/// an absolute path, or one with enough `..` to escape, is rejected.
pub fn is_contained(path: &Path) -> bool {
    let mut depth = 0i32;

    for component in path.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir => {
                depth -= 1;

                if depth < 0 {
                    return false;
                }
            }
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }

    true
}
