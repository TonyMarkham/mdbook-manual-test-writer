use crate::error::{AddressError as Error, AddressResult as Result};

use std::path::Path;

/// The field the aggregator writes its count of open findings into.
const UNRESOLVED: &str = "UNRESOLVED_COUNT:";

/// What an aggregate document says there is left to do.
#[derive(Debug)]
pub struct Summary {
    /// Blocking plus material findings, when the document said so plainly.
    ///
    /// `None` when the field is absent or unreadable, which is treated as
    /// "assume there is work" rather than as an error. Refusing to start over a
    /// formatting quirk would be the wrong way round: the cost of an
    /// unnecessary run is small, and the cost of skipping real findings is not.
    pub unresolved: Option<u32>,
}

impl Summary {
    /// Whether there is anything for the implementer to answer.
    pub fn has_work(&self) -> bool {
        self.unresolved != Some(0)
    }

    /// How the count reads, for a message.
    pub fn describe(&self) -> String {
        match self.unresolved {
            Some(count) => format!("UNRESOLVED_COUNT: {count}"),
            None => "UNRESOLVED_COUNT: unreadable".to_owned(),
        }
    }
}

/// Read what an aggregate document says is outstanding.
pub fn summarise(path: &Path) -> Result<Summary> {
    let text = std::fs::read_to_string(path).map_err(|error| Error::unreadable(path, error))?;

    Ok(Summary {
        unresolved: unresolved_count(&text),
    })
}

/// The first number under the `UNRESOLVED_COUNT:` heading.
///
/// The aggregator writes the value on the lines beneath the heading rather than
/// beside it, so this reads forward until it finds a number or hits the next
/// heading.
fn unresolved_count(text: &str) -> Option<u32> {
    let mut lines = text
        .lines()
        .skip_while(|line| !line.trim_start().starts_with(UNRESOLVED));

    // Step past the heading itself.
    lines.next()?;

    for line in lines {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            continue;
        }

        // A new heading means the field was left blank.
        if trimmed.ends_with(':') && trimmed.to_uppercase() == trimmed {
            return None;
        }

        if let Some(number) = trimmed
            .split(|character: char| !character.is_ascii_digit())
            .find(|part| !part.is_empty())
        {
            return number.parse().ok();
        }
    }

    None
}
