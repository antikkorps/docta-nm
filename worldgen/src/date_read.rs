//! A date read back from a source's words. The day and the month are decor
//! no fact records (crate::dates), so a question about them
//! (crate::date_parts) reads them where the sentence wrote them, and only
//! when that can be done for sure.

use crate::dates::{self, MONTHS};
use crate::split::Wording;

/// A date as a source wrote it: its month, and its day when the form has one.
pub type Read = (&'static str, Option<u8>);

/// How many times `needle` stands in `text` as words of its own: "9 March"
/// is not in "19 March".
fn occurs(text: &str, needle: &str) -> usize {
    let alone = |at: usize| !text[..at].ends_with(|c: char| c.is_alphanumeric());
    text.match_indices(needle)
        .filter(|(at, _)| alone(*at))
        .count()
}

/// The seen date form `template` writes its year in, longest first: "{m}
/// {y}" is the end of two others.
fn form_of(template: &str) -> Option<&'static str> {
    let mut seen = dates::forms_of(Wording::Seen).to_vec();
    seen.sort_by_key(|f| std::cmp::Reverse(f.len()));
    seen.into_iter()
        .find(|f| template.contains(&f.replace("{y}", "{o}")))
}

/// The date `text` gives `year` in, read back from the words: none unless
/// exactly one month (and day) fits `template`'s form, exactly once.
pub fn read(template: &str, text: &str, year: &str) -> Option<Read> {
    let form = form_of(template)?;
    let days: Vec<Option<u8>> = match form.contains("{d}") || form.contains("{D}") {
        true => (1..=28).map(Some).collect(),
        false => vec![None],
    };
    let written = |m: &str, d: Option<u8>| {
        let day = d.unwrap_or(0);
        form.replace("{m}", m)
            .replace("{d}", &day.to_string())
            .replace("{D}", &dates::ordinal(day))
            .replace("{y}", year)
    };
    let pairs = MONTHS
        .iter()
        .flat_map(|m| days.iter().map(move |d| (*m, *d)));
    let mut found = pairs.filter(|(m, d)| occurs(text, &written(m, *d)) > 0);
    let (first, second) = (found.next()?, found.next());
    (second.is_none() && occurs(text, &written(first.0, first.1)) == 1).then_some(first)
}

/// How many times `word` stands in `text` as the reader cuts it: runs of
/// letters and runs of digits, so "24th" holds "24".
pub fn times(text: &str, word: &str) -> usize {
    let run = |c: char| match word.starts_with(|w: char| w.is_ascii_digit()) {
        true => !c.is_ascii_digit(),
        false => !c.is_ascii_alphabetic(),
    };
    text.split(run).filter(|w| *w == word).count()
}
