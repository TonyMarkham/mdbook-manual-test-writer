/// How far apart two shares of the workspace may be and still count as equal.
const TOLERANCE: f64 = 1e-9;

/// Whether two floats are equal within [`TOLERANCE`].
pub(crate) fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < TOLERANCE
}

/// A count or index as a float, converted without a lossy cast.
pub(crate) fn to_float(value: usize) -> Result<f64, String> {
    u32::try_from(value)
        .map(f64::from)
        .map_err(|error| format!("{value} does not fit a u32: {error}"))
}
