//! How a source states a negated fact (docs/design-negation.md): each link
//! relation's clauses with the word that denies, "not" or "never".
//!
//! Each is the twin of a clause that states (crate::clauses): "{s} is a
//! member of {o}." and "{s} is not a member of {o}." differ by one word, so
//! the word is what must be read. No contraction ("isn't"), which would cut
//! the words another way. val and ood have a clause of their own each, made
//! of words the seen clauses use (tests/negated_sentences.rs).

use crate::model::Pred;
use crate::phrasings::{Phrasings, p};

/// The clauses denying `pred`, for the relations whose value is an entity;
/// none for a number, which this step never denies.
pub fn clauses(pred: Pred) -> Option<Phrasings> {
    match pred {
        Pred::LivesIn => Some(p(
            &[
                "{s} does not live in {o}.",
                "{s} does not dwell in {o}.",
                "{o} is not home to {s}.",
                "{s} has never settled in {o}.",
                "{s} is not a resident of {o}.",
            ],
            "{o} is not the home of {s}.",
            "The home of {s} is not {o}.",
        )),
        Pred::MemberOf => Some(p(
            &[
                "{s} is not a member of {o}.",
                "{s} does not belong to {o}.",
                "{o} does not have {s} as a member.",
                "{s} has never joined {o}.",
                "{s} is not enrolled in {o}.",
            ],
            "{o} is not guild to {s}.",
            "The guild of {s} is not {o}.",
        )),
        Pred::BasedIn => Some(p(
            &[
                "{s} is not based in {o}.",
                "{s} does not keep its seat in {o}.",
                "{o} is not the seat of {s}.",
                "{s} has never had its seat in {o}.",
            ],
            "{s} does not have its seat in {o}.",
            "The seat of {s} is not {o}.",
        )),
        _ => None,
    }
}

/// Every seen clause denying `pred`, for the export and the guards.
pub fn seen(pred: Pred) -> &'static [&'static str] {
    clauses(pred).map_or(&[], |c| c.seen)
}

/// The words these clauses write that a name could spell: never drawn as a
/// name when a world denies (crate::names), drawn as before otherwise.
pub const WORDS: [&str; 1] = ["never"];
