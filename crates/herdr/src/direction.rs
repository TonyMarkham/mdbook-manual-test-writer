/// Which side of the pane being split the new pane lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Directly to the right of the pane split from.
    Right,

    /// Directly below the pane split from.
    Down,
}

impl Direction {
    /// The value `herdr pane split --direction` takes.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Down => "down",
        }
    }
}
