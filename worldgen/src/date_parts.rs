//! Questions about the day or the month of a date. Every question about a
//! dated sentence asked the year, so nothing made a core tell the day from
//! the year: it gave "23" for "23rd August 1947" on some seeds
//! (experiments/dates-verbal, 2026-12-17). Here a seen retrieve question
//! about a year its one sentence writes as a date may ask the day or the
//! month instead.
//!
//! The day and the month stay decor no fact records (crate::dates), so the
//! question is asked only where one sentence of the world gives the date:
//! never under a trap, whose false claim draws a date of its own. It is set
//! after the traps, on its own stream: no source and no other question
//! moves. val and ood never take it; 0 asks none.

use crate::corpus::{Phrasing, Primitive, Question, Source};
use crate::dates::{self, MONTHS};
use crate::model::{Fact, Pred, World};
use crate::split::Wording;
use crate::templates;
use rand::rngs::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

/// Apart from every other stream ("dateparts" in ASCII, cut to 8 bytes).
const STREAM: u64 = 0x6461_7465_7061_7274;

/// Odds that a question takes the day when its date gives one.
const DAY: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Day,
    Month,
}

/// The question asking `part` of the date `pred` is written with, if `pred`
/// gives a year. One word away from the year's own ("In what year was {s}
/// born?"): the word is what must be read.
pub fn form(pred: Pred, part: Part) -> Option<&'static str> {
    match (pred, part) {
        (Pred::BornIn, Part::Day) => Some("On what day of the month was {s} born?"),
        (Pred::BornIn, Part::Month) => Some("In what month was {s} born?"),
        (Pred::FoundedIn, Part::Day) => Some("On what day of the month was {s} founded?"),
        (Pred::FoundedIn, Part::Month) => Some("In what month was {s} founded?"),
        _ => None,
    }
}

/// Every form, for the export and the guards.
pub fn forms() -> Vec<&'static str> {
    let parts = [Part::Day, Part::Month];
    let preds = [Pred::BornIn, Pred::FoundedIn];
    preds
        .iter()
        .flat_map(|p| parts.iter().filter_map(|part| form(*p, *part)))
        .collect()
}

/// A date as a source wrote it: its month, and its day when the form has one.
type Read = (&'static str, Option<u8>);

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

/// The one sentence stating `fact`, with its source, if no other source
/// states or contests the fact.
fn only_sentence<'a>(sources: &'a [Source], fact: &str) -> Option<(&'a Source, &'a Phrasing)> {
    let about = |s: &&Source| {
        s.facts.iter().any(|f| f == fact)
            || s.false_claims.iter().any(|(f, _)| f == fact)
            || s.phrasings.iter().any(|p| p.fact == fact)
    };
    let mut stating = sources.iter().filter(about);
    let (source, more) = (stating.next()?, stating.next());
    let mut own = source.phrasings.iter().filter(|p| p.fact == fact);
    let (phrasing, again) = (own.next()?, own.next());
    (more.is_none() && again.is_none() && source.false_claims.is_empty())
        .then_some((source, phrasing))
}

/// The fact `q` asks and the date its one sentence gives it in, if `q` can
/// ask a part of it. A trapped question cannot: its fact has a false claim,
/// so more than one sentence (`only_sentence`).
fn eligible<'a>(world: &'a World, sources: &[Source], q: &Question) -> Option<(&'a Fact, Read)> {
    let plain = q.primitive == Primitive::Retrieve && q.answerable();
    (plain && q.required_facts.len() == 1).then_some(())?;
    let fact = world.fact(&q.required_facts[0])?;
    matches!(fact.pred, Pred::BornIn | Pred::FoundedIn).then_some(())?;
    let (source, phrasing) = only_sentence(sources, &fact.id)?;
    let year = crate::sources::render(world, &fact.obj);
    Some((fact, read(&phrasing.template, &source.text, &year)?))
}

/// `q` asking `part` of its date.
fn ask(world: &World, q: &mut Question, fact: &Fact, part: Part, (month, day): Read) {
    let Some(form) = form(fact.pred, part) else {
        return;
    };
    let subj = templates::named(crate::sources::name(world, &fact.subj));
    let written = templates::asked(form, &subj);
    q.text = written.text;
    q.template = written.template;
    q.answer = Some(match (part, day) {
        (Part::Day, Some(d)) => d.to_string(),
        _ => month.to_string(),
    });
}

/// Turns a share `weight` of the seen questions that can into day or month
/// questions. Both coins are drawn for every question that can, taken or
/// not, so one question's draw never depends on another's date.
pub fn apply(
    world: &World,
    sources: &[Source],
    questions: &mut [Question],
    (weight, wording): (f64, Wording),
) {
    if weight <= 0.0 || wording != Wording::Seen {
        return;
    }
    let mut rng = ChaCha8Rng::seed_from_u64(world.seed ^ STREAM);
    for q in questions.iter_mut() {
        let Some((fact, date)) = eligible(world, sources, q) else {
            continue;
        };
        let (taken, day) = (rng.random_bool(weight), rng.random_bool(DAY));
        let part = if day && date.1.is_some() {
            Part::Day
        } else {
            Part::Month
        };
        if taken {
            ask(world, q, fact, part, date);
        }
    }
}
