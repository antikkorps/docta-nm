//! Full dates: real text mostly writes a year inside a date ("was born on
//! December 9, 1966"), and a core that only ever met the year alone copies
//! the number next to the verb, the day (experiments/real-unit, 2026-12-16).
//! Here a year a sentence gives after "in", "since" or "to" may be written
//! as a date. The fact stays the year: month and day are decor no fact
//! records, drawn on their own stream, and the answer is still the year.
//!
//! As the verbal forms, val and ood write forms of their own, so they can
//! show the year was read and not a seen date's last number. A hedged year
//! takes no date ("about March 9" would hedge the day). True sentences and
//! false-claim origins take one at the same odds; a copy repeats its
//! origin's. 0 writes none and moves no draw.

use crate::split::Wording;
use crate::templates::Written;
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::cell::RefCell;

/// The world's stream is 1, mentions' 2, frames' 3, common forms' 4,
/// openers' 5, hedges' 6, joiners' 7, verbal forms' 8.
const STREAM: u64 = 9;

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
]; // fmt: skip

/// The months as a name could spell them: never drawn as a name when dates
/// are written (crate::names), drawn as before otherwise.
pub const WORDS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
]; // fmt: skip

/// The word a dated sentence may open with that no template opens with: a
/// copy repeating it mid-way lowers it (crate::grammar::opening_words).
pub const OPENING: [&str; 1] = ["On"];

/// `{m}` the month, `{d}` the day, `{D}` the day as an ordinal ("9th"),
/// `{y}` the year. English writes a date many ways: the three commonest
/// (American, British, month alone) and two with an ordinal, so that no
/// single order of month, day and year can be learnt as the date.
const SEEN: [&str; 5] = [
    "{m} {d}, {y}",
    "{d} {m} {y}",
    "{m} {y}",
    "{m} {D}, {y}",
    "the {D} of {m} {y}",
];
/// val's own: the seen pieces, set another way.
const VAL: [&str; 2] = ["{m} of {y}", "{D} {m} {y}"];
/// ood's own, sealed.
const OOD: [&str; 2] = ["{d} {m}, {y}", "{m} the {D}, {y}"];

/// The date forms `wording` writes.
pub fn forms_of(wording: Wording) -> &'static [&'static str] {
    match wording {
        Wording::Seen => &SEEN,
        Wording::ValHeld => &VAL,
        Wording::OodHeld => &OOD,
    }
}

/// "1st", "22nd", "13th": the day as English says it aloud.
pub(crate) fn ordinal(day: u8) -> String {
    let suffix = match (day % 10, day % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{day}{suffix}")
}

/// Whether `form` gives a day: "on" then, where a year alone took "in".
fn with_day(form: &str) -> bool {
    form.contains("{d}") || form.contains("{D}")
}

/// Whether `template` writes its year in a date.
pub fn is_dated(template: &str) -> bool {
    template.contains("{m}")
}

/// A date drawn for a sentence: its form, month and day.
#[derive(Debug, Clone, Copy)]
pub struct Date {
    form: &'static str,
    month: &'static str,
    day: u8,
}

impl Date {
    pub fn day(&self) -> u8 {
        self.day
    }
}

/// The words a year may follow for a date to fit, with the one a day takes
/// in its place: "in 1966" is "on December 9, 1966" and "in December 1966".
const BEFORE: [(&str, &str); 4] = [
    ("in ", "on "),
    ("In ", "On "),
    ("since ", "since "),
    ("to ", "to "),
];

/// `w` with its year `value` written as `date`, or none when no date fits:
/// the year is not after one of BEFORE's words (a hedged one never is), or
/// it cannot be placed once for sure.
pub fn dated(date: Date, w: &Written, value: &str) -> Option<Written> {
    let at = crate::hedges::once(&w.text, value)?;
    (w.template.matches("{o}").count() == 1).then_some(())?;
    let slot = w.template.find("{o}")?;
    let (word, on) = BEFORE
        .into_iter()
        .find(|(b, _)| w.text[..at].ends_with(b) && w.template[..slot].ends_with(b))?;
    let before = if with_day(date.form) { on } else { word };
    // The template keeps its slots; the text fills them, the year last.
    let template = format!("{before}{}", date.form.replace("{y}", "{o}"));
    let text = template
        .replace("{m}", date.month)
        .replace("{d}", &date.day.to_string())
        .replace("{D}", &ordinal(date.day))
        .replace("{o}", value);
    Some(Written {
        text: splice(&w.text, at - word.len()..at + value.len(), &text),
        template: splice(&w.template, slot - word.len()..slot + 3, &template),
    })
}

/// `text` with `range` replaced by `with`.
fn splice(text: &str, range: std::ops::Range<usize>, with: &str) -> String {
    format!("{}{with}{}", &text[..range.start], &text[range.end..])
}

/// The dates' own draws: whether the next year sentence takes one, and which.
pub struct Draws {
    wording: Wording,
    weight: f64,
    /// 1 to 28 (every month has them), but for a number the world states or
    /// a false claim about it could (crate::liars::reach): a day must never
    /// pass for a value, true or false.
    days: Vec<u8>,
    rng: RefCell<ChaCha8Rng>,
}

impl Draws {
    /// `stated`: the numbers the world's facts give.
    pub fn new(world_seed: u64, weight: f64, wording: Wording, stated: &[i64]) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(world_seed);
        rng.set_stream(STREAM);
        let near = |d: i64, v: &i64| (d - v).abs() <= crate::liars::reach(*v);
        let free = |d: &u8| !stated.iter().any(|v| near(i64::from(*d), v));
        Self {
            wording,
            weight,
            days: (1..=28).filter(free).collect(),
            rng: RefCell::new(rng),
        }
    }

    /// A date for the next sentence giving a year, or none.
    pub fn pick(&self) -> Option<Date> {
        let mut rng = self.rng.borrow_mut();
        if self.weight <= 0.0 || !rng.random_bool(self.weight) {
            return None;
        }
        Some(Date {
            form: forms_of(self.wording).choose(&mut *rng).copied()?,
            month: MONTHS.choose(&mut *rng).copied()?,
            day: self.days.choose(&mut *rng).copied()?,
        })
    }
}
