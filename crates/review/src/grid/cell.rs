use crate::error::{ReviewError as Error, ReviewResult as Result};

use herdr::{Direction, Split};

/// The reviewer panes are laid out in two rows: the top row, then the bottom.
const ROWS: usize = 2;

/// The share of the workspace's height the top row keeps when the root pane is
/// split `down` for the bottom row, so the two rows are the same height.
const TOP_ROW_SHARE: f64 = 0.5;

/// One reviewer's pane in the grid, in the order the panes are made.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cell {
    /// Index of the lens this pane is for.
    pub(crate) lens: usize,

    /// The lens whose pane this one is split from. `None` is the workspace's
    /// root pane.
    pub(crate) from: Option<usize>,

    /// How the pane is split off `from`. `None` takes `from` as it is.
    pub(crate) split: Option<Split>,
}

/// The panes for `count` reviewers, in the order they have to be made.
///
/// Two rows of `count.div_ceil(2)`, the top row first, each read left to right
/// in lens order:
///
/// - lens 0 takes the root pane, which becomes the top row's first pane;
/// - the root pane is split `down`, keeping half, and the new pane below it is
///   the bottom row's first;
/// - within each row, the row's first pane is split `right` once for each
///   further pane. A new pane lands directly to the right of the pane it was
///   split from, so a row is made right to left. With `c` panes in the row,
///   the `k`-th split keeps `(c - k) / (c - k + 1)` for the first pane, which
///   leaves every pane in the row the same width.
///
/// A single reviewer takes the root pane and splits nothing.
///
/// # Errors
///
/// Fails only when `count` is too large to compute the grid for: an index
/// overflows, or a pane count does not fit the `u32` a ratio is worked out in.
pub(crate) fn grid(count: usize) -> Result<Vec<Cell>> {
    let overflow = || Error::layout_overflow(count);

    if count == 0 {
        return Ok(Vec::new());
    }

    let mut cells = Vec::with_capacity(count);

    cells.push(Cell {
        lens: 0,
        from: None,
        split: None,
    });

    if count == 1 {
        return Ok(cells);
    }

    let top = count.div_ceil(ROWS);
    let bottom = count.checked_sub(top).ok_or_else(overflow)?;

    // The down split comes before any right split. Made later, it would split
    // only the top-left pane rather than the whole width of the workspace.
    cells.push(Cell {
        lens: top,
        from: Some(0),
        split: Some(Split {
            direction: Direction::Down,
            ratio: TOP_ROW_SHARE,
        }),
    });

    // Each row as (index of its first lens, number of panes in it).
    for (first, width) in [(0, top), (top, bottom)] {
        // Before each split the row's first pane holds `kept + 1` pane widths:
        // its own and those still to be made. It keeps `kept` and gives one
        // away, and the new pane is the one `kept` places to its right.
        for kept in (1..width).rev() {
            let held = kept.checked_add(1).ok_or_else(overflow)?;
            let lens = first.checked_add(kept).ok_or_else(overflow)?;

            cells.push(Cell {
                lens,
                from: Some(first),
                split: Some(Split {
                    direction: Direction::Right,
                    ratio: share(count, kept, held)?,
                }),
            });
        }
    }

    Ok(cells)
}

/// `kept / held` as a float, converted without a lossy cast.
fn share(count: usize, kept: usize, held: usize) -> Result<f64> {
    let to_float = |value: usize| {
        u32::try_from(value)
            .map(f64::from)
            .map_err(|source| Error::layout_too_large(count, source))
    };

    Ok(to_float(kept)? / to_float(held)?)
}
