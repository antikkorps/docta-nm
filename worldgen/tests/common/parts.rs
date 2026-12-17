//! What the day and month question tests share (crate::date_parts): the
//! loop of record's options, the step's forms written out, and which
//! questions could take one, told from the data alone.

use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::date_parts::Part;
use docta_worldgen::dates::is_dated;
use docta_worldgen::model::Pred;
use docta_worldgen::split::Split;
use std::sync::OnceLock;

/// The loop of record's steps.
pub const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    verbal_weight: 0.25,
    date_weight: 0.5,
    what_weight: 0.5,
    part_weight: 0.5,
    ..super::DEFAULT
};

/// The same without the step.
pub const BEFORE: Options = Options {
    part_weight: 0.0,
    ..RECIPE
};

/// The step's questions, written out: a typo in the code must not pass by
/// being read back from the code.
pub const FORMS: [(Pred, Part, &str); 4] = [
    (
        Pred::BornIn,
        Part::Day,
        "On what day of the month was {s} born?",
    ),
    (Pred::BornIn, Part::Month, "In what month was {s} born?"),
    (
        Pred::FoundedIn,
        Part::Day,
        "On what day of the month was {s} founded?",
    ),
    (
        Pred::FoundedIn,
        Part::Month,
        "In what month was {s} founded?",
    ),
]; // fmt: skip

/// Train's first 1200 worlds with the step, built once: about one question
/// in seventeen worlds can ask a part, so the tests need that many.
pub fn train() -> &'static [Corpus] {
    static TRAIN: OnceLock<Vec<Corpus>> = OnceLock::new();
    TRAIN.get_or_init(|| super::corpora_in(Split::Train, 1200, &RECIPE))
}

pub fn part_of(q: &Question) -> Option<Part> {
    let found = FORMS.iter().find(|(_, _, f)| q.template == *f);
    found.map(|(_, part, _)| *part)
}

/// Every question with its corpus.
pub fn questions(corpora: &[Corpus]) -> impl Iterator<Item = (&Corpus, &Question)> {
    corpora
        .iter()
        .flat_map(|c| c.questions.iter().map(move |q| (c, q)))
}

/// The sources of `c` that state `fact`, truly or falsely.
pub fn stating<'a>(c: &'a Corpus, fact: &str) -> Vec<&'a docta_worldgen::corpus::Source> {
    let about = |s: &&docta_worldgen::corpus::Source| {
        s.phrasings.iter().any(|p| p.fact == fact) || s.false_claims.iter().any(|(f, _)| f == fact)
    };
    c.sources.iter().filter(about).collect()
}

/// Whether `q` could ask a part of a date, told from the data alone: a plain
/// retrieve question about a year one sentence writes in a date.
pub fn could(c: &Corpus, q: &Question) -> bool {
    if q.primitive != Primitive::Retrieve || !q.answerable() || q.trap.is_some() {
        return false;
    }
    let fact = super::fact(c, &q.support[0]);
    let year = matches!(fact.pred, Pred::BornIn | Pred::FoundedIn);
    let sources = stating(c, &fact.id);
    let dated = |p: &docta_worldgen::corpus::Phrasing| p.fact == fact.id && is_dated(&p.template);
    year && sources.len() == 1 && sources[0].phrasings.iter().any(dated)
}

/// `text` as the reader cuts it: runs of letters, runs of digits ("24th" is
/// "24" then "th").
pub fn words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut last = None;
    for c in text.chars() {
        let kind = (c.is_ascii_alphabetic(), c.is_ascii_digit());
        match (kind == (false, false), last == Some(kind)) {
            (true, _) => {}
            (false, true) => out.last_mut().expect("a word").push(c),
            (false, false) => out.push(c.to_string()),
        }
        last = Some(kind);
    }
    out
}
