use crate::error::{ReviewError as Error, ReviewResult as Result};

// The audit lenses, in the order the review contract uses them. The list lives
// in `common::passes` only, so the tool that starts the reviewers and the tools
// that read their reports cannot disagree about it.
//
// A lens changes emphasis, not mandatory coverage: every reviewer still owes
// the full diff. Convergence wants consecutive clean passes under all of them,
// which is why they are a fixed list rather than free text.
use common::passes::LENSES;

/// The lenses to run: all of them, or the single one named.
pub fn chosen(only: Option<&str>) -> Result<Vec<String>> {
    let Some(name) = only else {
        return Ok(LENSES.iter().map(|lens| (*lens).to_owned()).collect());
    };

    // A typo here would otherwise reach the reviewer as an instruction to audit
    // through a lens nobody defined, and it would invent one.
    if !LENSES.contains(&name) {
        return Err(Error::unknown_lens(name));
    }

    Ok(vec![name.to_owned()])
}
