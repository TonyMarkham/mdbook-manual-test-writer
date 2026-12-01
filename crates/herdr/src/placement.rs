use crate::{direction::Direction, split::Split};

/// How a new pane should be placed and whether it takes the screen.
#[derive(Debug, Clone, Copy, Default)]
pub struct Placement {
    /// Bring the workspace to the front.
    pub focus: bool,

    /// Split the pane named to [`crate::start_agent`] this way, instead of
    /// taking it.
    pub split: Option<Split>,
}

impl Placement {
    /// Front and centre, in the pane named to [`crate::start_agent`].
    #[must_use]
    pub const fn focused() -> Self {
        Self {
            focus: true,
            split: None,
        }
    }

    /// A new pane split off the one named to [`crate::start_agent`], left
    /// unfocused.
    #[must_use]
    pub const fn split_off(direction: Direction, ratio: f64) -> Self {
        Self {
            focus: false,
            split: Some(Split { direction, ratio }),
        }
    }
}
