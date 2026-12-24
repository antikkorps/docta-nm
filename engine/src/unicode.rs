//! What Python's patterns ask of a character (`\s`, `\d`, `\b`,
//! `str.isdigit`, `str.isupper`, `str.lower`). The tokens must be Python's
//! on every text, and Rust's own predicates are other sets (12,326 scalar
//! values part them), so the answers come from tables generated from
//! Python (`experiments/rust-tokens/tables.py`).

use crate::unicode_tables::{DECIMAL, DIGIT, SPACE, UPPER, WORD};

fn within(table: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    let found = table.binary_search_by(|&(first, last)| match () {
        () if last < c => std::cmp::Ordering::Less,
        () if first > c => std::cmp::Ordering::Greater,
        () => std::cmp::Ordering::Equal,
    });
    found.is_ok()
}

/// `\s`, and what `str.strip` removes.
pub fn is_space(c: char) -> bool {
    within(SPACE, c)
}

/// `\d`: a digit that a number is written with.
pub fn is_decimal(c: char) -> bool {
    within(DECIMAL, c)
}

/// `str.isdigit` on one character.
pub fn is_digit(c: char) -> bool {
    within(DIGIT, c)
}

/// A word character for `\b`: a letter, a number or the underscore.
pub fn is_word(c: char) -> bool {
    within(WORD, c)
}

/// `str.isupper` on one character.
pub fn is_upper(c: char) -> bool {
    within(UPPER, c)
}

/// `str.lower`. Rust's own lowering: the measure over every scalar value
/// found it equal to Python's.
pub fn lower(word: &str) -> String {
    word.to_lowercase()
}
