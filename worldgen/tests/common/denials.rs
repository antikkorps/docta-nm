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
