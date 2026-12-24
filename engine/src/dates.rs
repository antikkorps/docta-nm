//! The numbers of a date, read by the date's grammar (`dates.py`): which is
//! its day, which its year. The core sees a role, never a value.

use std::collections::BTreeMap;

use crate::words::is_number;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Day,
    Year,
}

const MONTHS: [&str; 12] = [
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
];
const ORDINAL: [&str; 4] = ["st", "nd", "rd", "th"];
/// A longer number beside a month is a year or a count, never its day.
const DAY_DIGITS: usize = 2;

type Roles = BTreeMap<usize, Role>;

/// Position of each number that belongs to a date, with its role.
pub fn roles(words: &[&str]) -> Roles {
    let mut out = Roles::new();
    for (at, word) in words.iter().enumerate() {
        if MONTHS.contains(word) {
            let day = day_before(words, at);
            out.extend(day.map(|d| (d, Role::Day)));
            out.extend(after(words, at, day.is_some()));
        }
    }
    out
}

fn word<'a>(words: &[&'a str], at: isize) -> Option<&'a str> {
    usize::try_from(at)
        .ok()
        .and_then(|at| words.get(at).copied())
}

fn number(words: &[&str], at: isize) -> bool {
    word(words, at).is_some_and(is_number)
}

fn small(words: &[&str], at: isize) -> bool {
    number(words, at) && word(words, at).is_some_and(|w| w.chars().count() <= DAY_DIGITS)
}

/// "3 July", "3rd July", "the 3rd of July".
fn day_before(words: &[&str], month: usize) -> Option<usize> {
    let mut at = month as isize - 1;
    if word(words, at) == Some("of") {
        at -= 1;
    }
    if word(words, at).is_some_and(|w| ORDINAL.contains(&w)) {
        at -= 1;
    }
    small(words, at).then_some(at as usize)
}

/// "July 1970", "July of 1970", after a day "3 July, 1970"; and with no day
/// before the month: "July 3, 1970", "July 3rd 1970", "July the 3rd, 1970",
/// or "July 3" alone.
fn after(words: &[&str], month: usize, has_day: bool) -> Roles {
    let month = month as isize;
    let lead = word(words, month + 1);
    if lead == Some("the") && !has_day {
        let day = month + 2;
        return if small(words, day) {
            day_then_year(words, day)
        } else {
            Roles::new()
        };
    }
    let skipped = lead == Some("of") || (lead == Some(",") && has_day);
    let first = if skipped { month + 2 } else { month + 1 };
    if !number(words, first) {
        return Roles::new();
    }
    if has_day || skipped || !small(words, first) {
        return Roles::from([(first as usize, Role::Year)]);
    }
    day_then_year(words, first)
}

fn day_then_year(words: &[&str], day: isize) -> Roles {
    let mut at = day + 1;
    if word(words, at).is_some_and(|w| ORDINAL.contains(&w)) {
        at += 1;
    }
    if word(words, at) == Some(",") {
        at += 1;
    }
    let mut out = Roles::from([(day as usize, Role::Day)]);
    out.extend(number(words, at).then_some((at as usize, Role::Year)));
    out
}
