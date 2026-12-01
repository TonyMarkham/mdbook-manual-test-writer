use std::{
    io::Error as IoError,
    path::{Path, PathBuf},
};

/// The audit lenses, in contract order.
///
/// The only list of them. `review` starts one reviewer per entry, and this
/// crate uses it to tell a finished pass from one still being written. Each name
/// is also the suffix of its review skill (`review-<lens>`) and its agent
/// (`audit-<lens>`).
pub const LENSES: [&str; 8] = [
    "plan-fidelity",
    "repo-directives",
    "truth-against-the-code",
    "layout-summary-and-links",
    "page-and-step-structure",
    "commands-platforms-and-elevation",
    "machine-safety",
    "book-wiring-and-rendering",
];

/// One numbered review pass on disk.
#[derive(Debug)]
pub struct Pass {
    pub index: u32,
    pub directory: PathBuf,

    /// Report files present, in lens order. Absent lenses are left out.
    pub reports: Vec<PathBuf>,

    /// Lenses with no report yet.
    pub missing: Vec<&'static str>,
}

impl Pass {
    /// Whether every lens wrote its report.
    pub fn finished(&self) -> bool {
        self.missing.is_empty()
    }
}

/// Every pass under `root`, oldest first. Empty when there are none.
///
/// A pass is a directory whose name parses as an integer, which is how `review`
/// names them. Anything else beside them is ignored, so an `aggregate/` or
/// `notes/` folder can live there without being mistaken for a pass.
pub fn passes(root: &Path) -> Result<Vec<Pass>, IoError> {
    let entries = std::fs::read_dir(root)?;

    let mut passes: Vec<Pass> = entries
        .filter_map(std::result::Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let index = entry.file_name().to_str()?.parse::<u32>().ok()?;
            Some(read(index, entry.path()))
        })
        .collect();

    passes.sort_by_key(|pass| pass.index);

    Ok(passes)
}

fn read(index: u32, directory: PathBuf) -> Pass {
    let mut reports = Vec::new();
    let mut missing = Vec::new();

    for lens in LENSES {
        let report = directory.join(format!("{lens}.md"));

        // Empty counts as absent. A reviewer that died mid-write leaves a file
        // with nothing in it, and treating that as a report would hand the
        // aggregator a lens that said nothing and let it call the pass complete.
        let written = std::fs::metadata(&report)
            .map(|metadata| metadata.len() > 0)
            .unwrap_or(false);

        if written {
            reports.push(report);
        } else {
            missing.push(lens);
        }
    }

    Pass {
        index,
        directory,
        reports,
        missing,
    }
}
