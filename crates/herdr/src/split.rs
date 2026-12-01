use crate::direction::Direction;

/// How to split a pane for a new one.
///
/// No `PartialEq`: `ratio` is a float, and floats are compared within a
/// tolerance, never with `==`.
#[derive(Debug, Clone, Copy)]
pub struct Split {
    /// Which side of the pane being split the new pane lands on.
    pub direction: Direction,

    /// The share of the space the pane being split keeps, between 0 and 1. The
    /// new pane gets the rest. Passed to `herdr pane split --ratio` as is.
    pub ratio: f64,
}
