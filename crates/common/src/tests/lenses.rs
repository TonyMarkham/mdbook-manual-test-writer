use crate::passes::LENSES;

use std::collections::HashSet;

/// How many lenses the review runs: `PLAN.md` step 2.
const LENS_COUNT: usize = 8;

/// The separator between the words of a lens name.
const WORD_SEPARATOR: char = '-';

/// Lowercase words joined by single hyphens, as a skill or agent name has to be.
fn is_hyphenated_lowercase(name: &str) -> bool {
    name.split(WORD_SEPARATOR)
        .all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase()))
}

#[test]
fn given_the_lens_list_when_counting_distinct_names_then_there_are_eight() -> Result<(), String> {
    // given
    let lenses = LENSES;

    // when
    let distinct: HashSet<&str> = lenses.iter().copied().collect();

    // then
    if lenses.len() == LENS_COUNT && distinct.len() == LENS_COUNT {
        Ok(())
    } else {
        Err(format!(
            "expected {LENS_COUNT} distinct lenses, got {lenses:?}"
        ))
    }
}

#[test]
fn given_the_lens_list_when_reading_each_name_then_each_is_lowercase_words_joined_by_hyphens()
-> Result<(), String> {
    // given
    let lenses = LENSES;

    // when
    let malformed = lenses.iter().find(|lens| !is_hyphenated_lowercase(lens));

    // then
    match malformed {
        Some(lens) => Err(format!("`{lens}` is not lowercase words joined by hyphens")),
        None => Ok(()),
    }
}
