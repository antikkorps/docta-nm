//! What Python's patterns ask of a character (`\s`, `\d`, `\b`,
//! `str.isdigit`, `str.isupper`, `str.lower`). The tokens must be Python's
//! on every text, and Rust's own predicates and lowering are other sets
//! (12,326 scalar values part them), so every answer comes from tables
//! generated from Python (`experiments/rust-tokens/tables.py`).

use crate::unicode_tables::{ALPHA, DECIMAL, DIGIT, LOWER, SPACE, UPPER, WORD};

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

/// `str.isalpha` on one character.
pub fn is_alpha(c: char) -> bool {
    within(ALPHA, c)
}

/// `str.lower`. A word outside ASCII is always one character (`WORD` in
/// `reading.py`), so each character is lowered alone, from Python's table:
/// Rust's own lowering knows capitals Python's Unicode does not.
pub fn lower(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    for c in word.chars() {
        match LOWER.binary_search_by_key(&(c as u32), |&(from, _)| from) {
            Ok(at) => out.push_str(LOWER[at].1),
            Err(_) => out.push(c.to_ascii_lowercase()),
        }
    }
    out
}
