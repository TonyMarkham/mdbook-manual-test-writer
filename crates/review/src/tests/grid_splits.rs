use crate::{grid::grid, tests::float::close};

use herdr::Direction;

/// The lens count `review` runs with: one reviewer per entry in
/// `common::passes::LENSES`.
const EIGHT_LENSES: usize = 8;

/// One expected cell: (lens, the lens it is split from, direction and ratio).
type Expected = (usize, Option<usize>, Option<(Direction, f64)>);

#[test]
fn given_eight_lenses_when_laying_out_the_grid_then_the_splits_match_the_plan() -> Result<(), String>
{
    // given
    let expected: [Expected; EIGHT_LENSES] = [
        (0, None, None),
        (4, Some(0), Some((Direction::Down, 1.0 / 2.0))),
        (3, Some(0), Some((Direction::Right, 3.0 / 4.0))),
        (2, Some(0), Some((Direction::Right, 2.0 / 3.0))),
        (1, Some(0), Some((Direction::Right, 1.0 / 2.0))),
        (7, Some(4), Some((Direction::Right, 3.0 / 4.0))),
        (6, Some(4), Some((Direction::Right, 2.0 / 3.0))),
        (5, Some(4), Some((Direction::Right, 1.0 / 2.0))),
    ];

    // when
    let cells = grid(EIGHT_LENSES).map_err(|error| error.to_string())?;

    // then
    if cells.len() != expected.len() {
        return Err(format!(
            "{} cells, expected {}",
            cells.len(),
            expected.len()
        ));
    }

    for (cell, (lens, from, split)) in cells.iter().zip(expected) {
        let same_split = match (cell.split, split) {
            (None, None) => true,
            (Some(actual), Some((direction, ratio))) => {
                actual.direction == direction && close(actual.ratio, ratio)
            }
            (None, Some(_)) | (Some(_), None) => false,
        };

        if cell.lens != lens || cell.from != from || !same_split {
            return Err(format!("got {cell:?}, expected {:?}", (lens, from, split)));
        }
    }

    Ok(())
}

#[test]
fn given_one_lens_when_laying_out_the_grid_then_it_takes_the_root_pane_and_splits_nothing()
-> Result<(), String> {
    // given
    let count = 1;

    // when
    let cells = grid(count).map_err(|error| error.to_string())?;

    // then
    let only_root = cells.len() == count
        && cells
            .iter()
            .all(|cell| cell.lens == 0 && cell.from.is_none() && cell.split.is_none());

    if only_root {
        Ok(())
    } else {
        Err(format!("got {cells:?}"))
    }
}

#[test]
fn given_no_lenses_when_laying_out_the_grid_then_no_panes_are_made() -> Result<(), String> {
    // given
    let count = 0;

    // when
    let cells = grid(count).map_err(|error| error.to_string())?;

    // then
    if cells.is_empty() {
        Ok(())
    } else {
        Err(format!("got {cells:?}"))
    }
}
