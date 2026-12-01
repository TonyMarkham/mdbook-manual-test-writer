/// The text with every line mentioning `needle` taken out.
///
/// Used when a placeholder has nothing to fill it. Replacing it with an empty
/// string would leave its label behind, and a bare `Reference Docs:` reads as a
/// question the session cannot answer.
pub fn without_lines_holding(text: &str, needle: &str) -> String {
    text.lines()
        .filter(|line| !line.contains(needle))
        .collect::<Vec<_>>()
        .join("\n")
}
