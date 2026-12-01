use crate::grid::grid;

use herdr::Direction;

/// A pane's place in the workspace, as shares of its width and height.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rect {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

/// The whole workspace, which the root pane starts out as.
const WHOLE: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 1.0,
    height: 1.0,
};

/// Carry out the grid for `count` lenses the way herdr does, and give each
/// lens's pane, in lens order.
///
/// The pane split keeps `ratio` of its space, and the new pane lands directly
/// right of it or below it.
pub(crate) fn lay_out(count: usize) -> Result<Vec<Rect>, String> {
    let cells = grid(count).map_err(|error| error.to_string())?;
    let mut panes: Vec<Option<Rect>> = vec![None; count];

    for cell in cells {
        let rect = match (cell.from, cell.split) {
            (None, None) => WHOLE,
            (Some(from), Some(split)) => {
                let parent = panes
                    .get_mut(from)
                    .and_then(Option::as_mut)
                    .ok_or(format!("lens {} split from unmade pane {from}", cell.lens))?;

                match split.direction {
                    Direction::Right => {
                        let kept = parent.width * split.ratio;
                        let made = Rect {
                            x: parent.x + kept,
                            width: parent.width - kept,
                            ..*parent
                        };
                        parent.width = kept;
                        made
                    }
                    Direction::Down => {
                        let kept = parent.height * split.ratio;
                        let made = Rect {
                            y: parent.y + kept,
                            height: parent.height - kept,
                            ..*parent
                        };
                        parent.height = kept;
                        made
                    }
                }
            }
            (None, Some(_)) | (Some(_), None) => {
                return Err(format!("{cell:?} is neither the root pane nor a split"));
            }
        };

        let slot = panes
            .get_mut(cell.lens)
            .ok_or(format!("lens {} is out of range", cell.lens))?;

        if slot.replace(rect).is_some() {
            return Err(format!("lens {} was given two panes", cell.lens));
        }
    }

    panes
        .into_iter()
        .enumerate()
        .map(|(lens, pane)| pane.ok_or(format!("lens {lens} got no pane")))
        .collect()
}
