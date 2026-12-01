use crate::tests::{
    float::{close, to_float},
    rect::lay_out,
};

use std::ops::RangeInclusive;

/// Lens counts the geometry is checked for: every count from a two-pane grid
/// up to one past the eight `review` runs with, so both odd and even rows are
/// covered.
const COUNTS: RangeInclusive<usize> = 2..=9;

/// The grid's two rows: the top row, then the bottom.
const ROWS: usize = 2;

/// The bottom row starts halfway down the workspace, and both rows are this tall.
const ROW_HEIGHT: f64 = 0.5;

#[test]
fn given_two_to_nine_lenses_when_the_splits_are_carried_out_then_panes_read_in_lens_order_with_equal_widths()
-> Result<(), String> {
    for count in COUNTS {
        // given
        let top = count.div_ceil(ROWS);
        let bottom = count / ROWS;

        // when
        let panes = lay_out(count)?;

        // then
        for (lens, pane) in panes.iter().enumerate() {
            let (row_y, column, row_width) = match lens.checked_sub(top) {
                None => (0.0, lens, top),
                Some(column) => (ROW_HEIGHT, column, bottom),
            };

            let want_width = 1.0 / to_float(row_width)?;
            let want_x = to_float(column)? * want_width;

            if !close(pane.y, row_y)
                || !close(pane.height, ROW_HEIGHT)
                || !close(pane.x, want_x)
                || !close(pane.width, want_width)
            {
                return Err(format!("{count} lenses: lens {lens} is at {pane:?}"));
            }
        }
    }

    Ok(())
}
