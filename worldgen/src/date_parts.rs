//! Questions about the day or the month of a date. Every question about a
//! dated sentence asked the year, so nothing made a core tell the day from
//! the year: it gave "23" for "23rd August 1947" on some seeds
//! (experiments/dates-verbal, 2026-12-17). Here a seen retrieve question
//! about a year its one sentence writes as a date may ask the day or the
//! month instead.
//!
//! The day and the month stay decor no fact records (crate::dates), so the
//! question is asked only where one sentence of the world gives the date:
//! never under a trap, whose false claim draws a date of its own. A part
//! goes unanswered as often as a year does: a question about a year no
//! source states may ask a part too, else the wording alone would say "there
//! is an answer". All is set after the traps, on its own stream: no source
//! and no other question moves. val and ood never take it; 0 asks none.

use crate::corpus::{Phrasing, Primitive, Question, Source};
pub use crate::date_read::read;
use crate::date_read::{Read, times};
use crate::model::{Fact, Pred, World};
use crate::split::Wording;
use crate::templates;
use rand::rngs::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

/// Apart from every other stream ("dateparts" in ASCII, cut to 8 bytes).
const STREAM: u64 = 0x6461_7465_7061_7274;

/// Odds that a question takes the day when its date gives one.
const DAY: f64 = 0.5;

/// Odds that a date gives a day: four seen forms of five (crate::dates). A
/// question with no date to read draws it, to ask the day as often.
const WITH_DAY: f64 = 0.8;

/// The share of the answerable one-hop year questions that can ask a part
/// (their one sentence is dated, out of a trap), measured on train's first
/// 1 200 worlds of the loop of record: 88 of 703. An unanswerable one takes
/// a part at these odds times the weight, so both kinds turn as often
/// (tests/date_parts_corpus.rs holds the two shares together).
const CAN: f64 = 0.125;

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

/// The one sentence stating `fact`, with its source, if no other source
/// states it or contests it (a false origin and its copies carry the claim).
fn only_sentence<'a>(sources: &'a [Source], fact: &str) -> Option<(&'a Source, &'a Phrasing)> {
    let about = |s: &&Source| {
        s.facts.iter().any(|f| f == fact) || s.false_claims.iter().any(|(f, _)| f == fact)
    };
    let mut stating = sources.iter().filter(about);
    let (source, more) = (stating.next()?, stating.next());
    let phrasing = source.phrasings.iter().find(|p| p.fact == fact)?;
    more.is_none().then_some((source, phrasing))
}

/// What answers `part` of `date`, if the date gives it.
fn answer(part: Part, (month, day): Read) -> Option<String> {
    match part {
        Part::Day => day.map(|d| d.to_string()),
        Part::Month => Some(month.to_string()),
    }
}

/// The year fact `q` asks with one hop, answerable or not. A question a
/// trap made undecidable has no absent fact: it never takes a part.
fn year_fact<'a>(world: &'a World, q: &Question) -> Option<&'a Fact> {
    (q.shape == Primitive::Retrieve).then_some(())?;
    let id = match q.answerable() {
        true => q.required_facts.first()?,
        false => q.absent_fact.as_ref()?,
    };
    let fact = world.fact(id)?;
    matches!(fact.pred, Pred::BornIn | Pred::FoundedIn).then_some(fact)
}

/// The date the one sentence of `fact` gives it in, read back for sure.
fn date_of(world: &World, sources: &[Source], fact: &Fact) -> Option<(Read, String)> {
    let (source, phrasing) = only_sentence(sources, &fact.id)?;
    let year = crate::sources::render(world, &fact.obj);
    let date = read(&phrasing.template, &source.text, &year)?;
    Some((date, source.text.clone()))
}

/// `q` asking `part`, answered by `answer` if it has one.
fn ask(world: &World, q: &mut Question, fact: &Fact, part: Part, answer: Option<String>) {
    let Some(form) = form(fact.pred, part) else {
        return;
    };
    let subj = templates::named(crate::sources::name(world, &fact.subj));
    let written = templates::asked(form, &subj);
    q.text = written.text;
    q.template = written.template;
    q.answer = answer;
}

/// The part an answerable `q` may ask and its answer: the day or the month
/// of its one date, when that word stands once in the source (the reader
/// counts every place the answer stands as right).
fn stated(rng: &mut ChaCha8Rng, date: Read, text: &str, weight: f64) -> Option<(Part, String)> {
    let (taken, day) = (rng.random_bool(weight), rng.random_bool(DAY));
    let part = match day && date.1.is_some() {
        true => Part::Day,
        false => Part::Month,
    };
    let answer = answer(part, date)?;
    (taken && times(text, &answer) == 1).then_some((part, answer))
}

/// The part an unanswerable `q` may ask: as often as an answerable one.
fn absent(rng: &mut ChaCha8Rng, weight: f64) -> Option<Part> {
    let (taken, day) = (
        rng.random_bool(weight * CAN),
        rng.random_bool(DAY * WITH_DAY),
    );
    taken.then_some(if day { Part::Day } else { Part::Month })
}

/// Turns a share `weight` of the seen year questions that can into day or
/// month questions. The coins are drawn for every such question, taken or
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
        let Some(fact) = year_fact(world, q) else {
            continue;
        };
        if !q.answerable() {
            if let Some(part) = absent(&mut rng, weight) {
                ask(world, q, fact, part, None);
            }
        } else if let Some((date, text)) = date_of(world, sources, fact)
            && let Some((part, answer)) = stated(&mut rng, date, &text, weight)
        {
            ask(world, q, fact, part, Some(answer));
        }
    }
}
