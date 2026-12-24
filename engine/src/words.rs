//! The words a core reads and the names of a question, as `reading.py`
//! (`WORD`) and `shortcut.py` (`NAME`) cut them. Written by hand: two small
//! patterns do not justify a regular expression library.

use crate::unicode::{is_alpha, is_decimal, is_digit, is_space, is_upper, is_word};

/// `WORD.findall`: runs of ASCII letters, runs of digits, and any other
/// character that is not a space, alone.
pub fn words(text: &str) -> Vec<&str> {
    let run = |rest: &str, keep: fn(char) -> bool| rest.find(|c| !keep(c)).unwrap_or(rest.len());
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let end = if first.is_ascii_alphabetic() {
            run(rest, |c| c.is_ascii_alphabetic())
        } else if is_decimal(first) {
            run(rest, is_decimal)
        } else {
            first.len_utf8()
        };
        if !is_space(first) {
            out.push(&rest[..end]);
        }
        rest = &rest[end..];
    }
    out
}

/// `str.isdigit`: every character is a digit, and there is one.
pub fn is_number(word: &str) -> bool {
    !word.is_empty() && word.chars().all(is_digit)
}

/// `str.isalpha`: every character is a letter, and there is one.
pub fn is_letters(word: &str) -> bool {
    !word.is_empty() && word.chars().all(is_alpha)
}

pub fn starts_upper(word: &str) -> bool {
    word.chars().next().is_some_and(is_upper)
}

/// `str.strip`.
pub fn strip(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// `NAME.finditer` on `text`: a capital then lowercase letters, all ASCII,
/// standing as a whole word. Where each starts and ends.
pub fn names(text: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut before: Option<char> = None;
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let apart = before.is_none_or(|b| !is_word(b));
        match name_end(text, at, c).filter(|_| apart) {
            Some(end) => {
                found.push((at, end));
                // Its last letter now stands before what follows.
                (before, at) = (text[..end].chars().next_back(), end);
            }
            None => (before, at) = (Some(c), at + c.len_utf8()),
        }
    }
    found
}

/// Where the name that starts at `at` ends, if one starts there.
fn name_end(text: &str, at: usize, first: char) -> Option<usize> {
    if !first.is_ascii_uppercase() {
        return None;
    }
    let tail = &text[at + 1..];
    let run = tail
        .find(|c: char| !c.is_ascii_lowercase())
        .unwrap_or(tail.len());
    let end = at + 1 + run;
    let whole = text[end..].chars().next().is_none_or(|next| !is_word(next));
    (run > 0 && whole).then_some(end)
}
