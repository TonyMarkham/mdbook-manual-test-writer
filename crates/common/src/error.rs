use std::error::Error as StdError;

/// Print the error and every error it wraps.
///
/// The wrapped ones carry the detail worth having: a path that does not exist, a
/// refusal from git. Printing only the outermost message throws that away.
pub fn report(error: &dyn StdError) {
    eprintln!("error: {error}");

    let mut cause = error.source();

    while let Some(current) = cause {
        eprintln!("  caused by: {current}");
        cause = current.source();
    }
}
