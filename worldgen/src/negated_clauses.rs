//! How a source states a negated fact (docs/design-negation.md): each link
//! relation's clauses with the word that denies, "not" or "never".
//!
//! Each stays close to a clause that states (crate::clauses): "{s} is a
//! member of {o}." and "{s} is not a member of {o}." differ by one word, so
//! the word is what must be read; "{s} does not live in {o}." changes the
//! verb's form too, as English does. No contraction ("isn't"), which would
//! cut the words another way.
//!
//! val and ood have a clause of their own each, made of words the seen
//! clauses use. ood's is its own stating clause with "not"; val's never is
//! ood's, else val would read the pairing ood holds out
//! (tests/negated_clauses.rs).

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
            "The home of {s} is not {o}.",
            "{o} is not the home of {s}.",
        )),
        Pred::MemberOf => Some(p(
            &[
                "{s} is not a member of {o}.",
                "{s} does not belong to {o}.",
                "{o} does not have {s} as a member.",
                "{s} has never joined {o}.",
                "{s} is not enrolled in {o}.",
            ],
            "{o} is not the guild of {s}.",
            "{o} is not guild to {s}.",
        )),
        Pred::BasedIn => Some(p(
            &[
                "{s} is not based in {o}.",
                "{s} does not keep its seat in {o}.",
                "{o} is not the seat of {s}.",
                "{s} has never had its seat in {o}.",
            ],
            "The seat of {s} is not {o}.",
            "In {o}, {s} does not have its seat.",
        )),
        _ => None,
    }
}

/// The questions asking what `pred` is denied for, for the same relations.
/// The seen ones are the seen questions with "not" or "never"
/// (crate::phrasings) and the seen denying clauses asked; ood's is its
/// own question with "not", val's is val's, as for the clauses above.
/// A guild's are here for the day it is asked: a question asks a subject
/// with two denials, a person (crate::negated_questions).
pub fn questions(pred: Pred) -> Option<Phrasings> {
    match pred {
        Pred::LivesIn => Some(p(
            &[
                "In which city does {s} not live?",
                "Which city is not home to {s}?",
                "In which city does {s} not dwell?",
                "Which city is {s} not a resident of?",
                "In which city has {s} never settled?",
            ],
            "Which city does {s} not live in?",
            "Which city is not the home of {s}?",
        )),
        Pred::MemberOf => Some(p(
            &[
                "Which guild does {s} not belong to?",
                "Which guild does not have {s} as a member?",
                "Which guild has {s} never joined?",
                "Which guild is {s} not enrolled in?",
                "In which guild does {s} not hold a place?",
            ],
            "Which guild is {s} not a member of?",
            "What is not the guild of {s}?",
        )),
        Pred::BasedIn => Some(p(
            &[
                "In which city is {s} not based?",
                "Which city does not hold the seat of {s}?",
                "In which city does {s} not have its headquarters?",
                "In which city does {s} not keep its seat?",
                "In which city has {s} never had its seat?",
            ],
            "Which city is {s} not based in?",
            "Which city is not the seat of {s}?",
        )),
        _ => None,
    }
}

/// The words these clauses write that a name could spell: never drawn as a
/// name when a world denies (crate::names), drawn as before otherwise.
pub const WORDS: [&str; 1] = ["never"];
