//! Ten more clauses per relation, and one more for val and for ood.
//!
//! A Read core learns which phrase of a question goes with which phrase of
//! a sentence: on a pairing it never saw (val's "{s} sits in {o}." under
//! "Which city is the seat of {s}?") it reads right on some seeds and not
//! on others (experiments/question-grammar, experiments/hidden-words,
//! 2026-12-20). Anything that breaks the pairing steadies it; hiding words
//! does, at a cost on comparisons. Here the pairings are made many and
//! rare instead: a share of the sentences takes one of ten added clauses,
//! in every form of the grammar.
//!
//! Some come from real text, ranked on the half kept for choosing words
//! ("remains in", "placed in", "part of", "attached to", "admitted into",
//! "entered into"); the others are written by hand. As the first clauses,
//! none states or implies another fact, and no two relations share their
//! distinctive words.
//!
//! val and ood each write one clause of their own, of seen words: with the
//! clause each already had, a relation is measured on two unseen clauses.
//! On a stream of their own; 0 writes none and moves no draw. A frame, a
//! common form or a verbal form drawn for a sentence keeps it, and no other
//! sentence changes its wording; as with the verbal forms, a mention may
//! move where mentions are written (their draws depend on the sentence).

use crate::frame_draws::{Family, FrameDraws};
use crate::grammar::with_pronouns;
use crate::model::Pred;
use crate::split::Wording;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// The world's stream is 1, mentions' 2, frames' 3, common forms' 4,
/// openers' 5, hedges' 6, joiners' 7, verbal forms' 8, dates' 9.
const STREAM: u64 = 10;

/// Words the clauses write that a name could spell: never drawn as a name
/// when the clauses are written, and still drawn when they are not, so a
/// run at weight 0 keeps every world it had.
pub const WORDS: &[&str] = &[
    "gives", "banner", "life", "began", "lines", "together", "tape", "stature",
];

pub fn excluded_names(weight: f64) -> &'static [&'static str] {
    if weight > 0.0 { WORDS } else { &[] }
}

/// The clauses `wording` adds for `pred`: ten seen, one for val, one for ood.
pub fn added(wording: Wording, pred: Pred) -> &'static [&'static str] {
    let (seen, val, ood) = crate::more_clause_list::of(pred);
    match wording {
        Wording::Seen => seen,
        Wording::ValHeld => val,
        Wording::OodHeld => ood,
    }
}

/// Every added clause, of every wording and relation.
pub fn every() -> impl Iterator<Item = &'static str> {
    let wordings = [Wording::Seen, Wording::ValHeld, Wording::OodHeld];
    Pred::ALL
        .into_iter()
        .flat_map(move |p| wordings.into_iter().flat_map(move |w| added(w, p)))
        .copied()
}

/// Each added clause of `wording` for `pred`, in every form of the grammar.
pub fn clauses_in_wording(wording: Wording, pred: Pred) -> Vec<String> {
    by_clause(wording, pred).into_iter().flatten().collect()
}

/// The same, clause by clause: an object-first clause takes no aside, so
/// it has far fewer forms than the others.
fn by_clause(wording: Wording, pred: Pred) -> Vec<Vec<String>> {
    let clauses = added(wording, pred).iter();
    clauses.map(|c| crate::grammar::forms(c)).collect()
}

/// Every form `pred`'s seen added clauses are written in, named and by
/// pronoun.
pub fn forms(pred: Pred) -> Vec<String> {
    with_pronouns(pred, clauses_in_wording(Wording::Seen, pred))
}

/// Every form `wording`'s added clauses are written in for `pred`.
pub fn held_forms(wording: Wording, pred: Pred) -> Vec<String> {
    with_pronouns(pred, clauses_in_wording(wording, pred))
}

/// The wording whose added clause wrote `template`, if one did.
pub fn wording_of(template: &str) -> Option<Wording> {
    static ALL: OnceLock<Vec<(Wording, BTreeSet<String>)>> = OnceLock::new();
    let every = || {
        [Wording::Seen, Wording::ValHeld, Wording::OodHeld]
            .into_iter()
            .map(|w| {
                (
                    w,
                    Pred::ALL
                        .into_iter()
                        .flat_map(|p| held_forms(w, p))
                        .collect(),
                )
            })
            .collect()
    };
    let sets = ALL.get_or_init(every);
    sets.iter()
        .find(|(_, s)| s.contains(template))
        .map(|(w, _)| *w)
}

/// The added clauses' own draws, over the clauses `wording` writes: a
/// clause first, then one of its forms.
pub fn draws(world_seed: u64, weight: f64, wording: Wording) -> FrameDraws {
    let clauses: fn(Pred) -> Vec<Vec<String>> = match wording {
        Wording::Seen => |p| by_clause(Wording::Seen, p),
        Wording::ValHeld => |p| by_clause(Wording::ValHeld, p),
        Wording::OodHeld => |p| by_clause(Wording::OodHeld, p),
    };
    FrameDraws::over(world_seed, weight, STREAM, Family::ByClause(clauses)).held(wording)
}
