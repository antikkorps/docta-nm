//! The negated facts of a corpus and the questions that ask them
//! (docs/design-negation.md).

use docta_worldgen::corpus::{Corpus, Question, Source};
use docta_worldgen::model::Fact;

/// The negated fact `q` asks, stated or kept out, if it asks one.
pub fn denial<'a>(c: &'a Corpus, q: &Question) -> Option<&'a Fact> {
    let id = q.required_facts.first().or(q.absent_fact.as_ref())?;
    c.world.fact(id).filter(|f| f.negated)
}

/// The sources stating `fact`.
pub fn stating<'a>(c: &'a Corpus, fact: &str) -> Vec<&'a Source> {
    let states = |s: &&Source| s.facts.iter().any(|f| f == fact);
    c.sources.iter().filter(states).collect()
}

/// Every question asking a negated fact, with its world and that fact.
pub fn asked(worlds: &[Corpus]) -> Vec<(&Corpus, &Question, &Fact)> {
    let mut out = Vec::new();
    for c in worlds {
        for q in &c.questions {
            out.extend(denial(c, q).map(|d| (c, q, d)));
        }
    }
    out
}

/// The case a negated fact makes of a one-hop question out of a trap, as
/// eval tells it (docta_eval.polarity): what is asked, and what the sources
/// state of the same subject and relation.
pub fn case(c: &Corpus, q: &Question) -> Option<&'static str> {
    use docta_worldgen::corpus::Primitive;
    if q.shape != Primitive::Retrieve || q.trap.is_some() {
        return None;
    }
    let id = q.required_facts.first().or(q.absent_fact.as_ref())?;
    let fact = c.world.fact(id)?;
    let twin =
        |f: &&Fact| (&f.subj, f.pred) == (&fact.subj, fact.pred) && f.negated != fact.negated;
    let other_said = c
        .world
        .facts
        .iter()
        .filter(twin)
        .any(|f| !stating(c, &f.id).is_empty());
    Some(match (fact.negated, q.answerable(), other_said) {
        (true, true, false) => "denial_stated_alone",
        (true, true, true) => "denial_beside_plain",
        (true, false, true) => "denial_asked_plain_only",
        (true, false, false) => "denial_asked_neither",
        (false, true, true) => "plain_beside_denial",
        (false, false, true) => "plain_asked_denial_only",
        (false, _, false) => return None,
    })
}

pub const CASES: [&str; 6] = [
    "denial_stated_alone",
    "denial_beside_plain",
    "denial_asked_plain_only",
    "denial_asked_neither",
    "plain_beside_denial",
    "plain_asked_denial_only",
];
