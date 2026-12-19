//! What the question forms' tests share: the recipe with and without the
//! step, and the form a question was said in.

use super::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Question};
use docta_worldgen::question_forms::{closes, formed, leads};
use docta_worldgen::split::{Split, Wording};
use std::collections::BTreeSet;

/// The loop of record's steps, the added wordings, and this one.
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
    question_weight: 0.5,
    comparison_weight: 0.5,
    form_weight: 0.5,
    ..DEFAULT
};

/// The same without the step.
pub const BEFORE: Options = Options {
    form_weight: 0.0,
    ..RECIPE
};

pub type Form = (Option<&'static str>, Option<&'static str>);

/// The (lead, close) `said` was said in, read back by saying the question
/// it was (`clause`) in every form of `wording`: none, or exactly one.
pub fn form_of(said: &Question, clause: &Question, wording: Wording) -> Option<Form> {
    let closes = || std::iter::once(None).chain(closes(wording).into_iter().map(Some));
    let leads = std::iter::once(None).chain(leads(wording).into_iter().map(Some));
    let mut found = leads
        .flat_map(|l| closes().map(move |c| (l, c)))
        .filter(|(l, c)| l.is_some() || c.is_some())
        .filter(|(l, c)| {
            formed(&clause.text, &clause.template, *l, *c)
                == (said.text.clone(), said.template.clone())
        });
    let first = found.next();
    assert!(found.next().is_none(), "{}: two forms", said.text);
    first
}

pub fn pairs(split: Split, n: u64) -> Vec<(Corpus, Corpus)> {
    corpora_in(split, n, &RECIPE)
        .into_iter()
        .zip(corpora_in(split, n, &BEFORE))
        .collect()
}

/// The words a lead, a close or a clause says, small ones apart.
pub fn own(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| w.len() > 3)
        .map(str::to_ascii_lowercase)
        .collect()
}
