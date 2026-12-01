PASS:
- 002

BLOCKING:
none

MATERIAL:
1. crates/herdr/src/lib.rs:120-139, crates/herdr/src/direction.rs:13-18, crates/review/src/session.rs:94-131 — No test would fail if the herdr side of the new grid regressed: `Direction::as_str`, the `pane split --pane <id> --direction <d> --ratio <r>` arguments `start_agent` builds, and `session::start` turning each `Cell` into a `Placement` and looking up its source pane. The grid tests stop at `grid()`'s output.
   breaks: whoever runs `review` after such a regression (swapped directions, a dropped `--ratio`, the wrong pane looked up) gets the eight reviewer panes stacked or mis-sized, the failure step 2 exists to fix, while `cargo test` stays green until a live herdr run.
   remedies: unit-test `Direction::as_str` and move the split arguments and the cell-to-placement mapping into pure functions that can be tested without herdr; or test the existing code through some other seam that does not need a herdr server.

NEEDS_DECISION:
none

UNRESOLVED_COUNT:
- 1
