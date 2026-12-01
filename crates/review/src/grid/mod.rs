//! Where each reviewer's pane goes in the review workspace.
//!
//! Eight reviewers side by side, each new pane halving the last, leaves most of
//! them too narrow to use, so they are laid out as a grid of two rows instead.

mod cell;

// ---------------------------------------------------------------------------------------------- //

pub(crate) use crate::grid::cell::grid;
