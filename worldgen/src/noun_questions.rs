//! "{lead} {noun} of {s}?": a question built from two parts, a lead and the
//! noun of what is asked. Train asked "What is the ... of {s}?" for a number
//! 16,630 times, for a name 4,929 times and for a name with two nouns only ("home city",
//! "headquarters city"), so a core read val's own "What is the guild of
//! {s}?" as asking a number on one seed and not on another
//! (experiments/relation-clauses, 2026-12-20). Here a share of train's and
//! test's one-hop and two-hop questions takes one of six leads before its
//! predicate's noun: every noun, "guild" too, is asked by six leads, and a
//! question asking a name takes a form four times as often as one asking a
//! number, so a lead asks a name nearly as often as a number.
//!
//! A lead writes no word a source writes but "is" and "the", which every
//! source writes: the search weighs a question's rare words most, and a
//! word of the sources would bring other excerpts (tests/noun_questions.rs,
//! as for crate::question_forms). So no "tell", "ask", "would" or "may".
//!
//! No lead is "What is" or "What was": val's and ood's own questions stay
//! combinations train never wrote. The elevation has no noun here: "What is
//! the elevation of {s}, in metres?" is ood's, and ood's words stay as far
//! from train as they were. val and ood never take a form; 0 asks none.

use crate::model::Pred;
use rand::rngs::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

// Mixed into the world seed ("nounques" in ASCII): the forms' own stream,
// so the main stream's draws stay as they were.
const STREAM: u64 = 0x6e6f_756e_7175_6573;

/// What a form starts with, up to the noun.
pub const LEADS: [&str; 6] = [
    "Which is the",
    "You know the",
    "We need the",
    "We want the",
    "Find me the",
    "Get me the",
];

/// A question asking a name takes a form this many times as often as one
/// asking a number.
const NAMES_PER_NUMBER: f64 = 4.0;

/// The words a name could spell: never drawn as a name when the forms are
/// asked (crate::names), drawn as before otherwise.
pub const WORDS: [&str; 0] = [];

/// The noun asking `pred` and what follows `{s}`, where there is one.
pub fn noun(pred: Pred) -> Option<(&'static str, &'static str)> {
    Some(match pred {
        Pred::FoundedIn => ("founding year", ""),
        Pred::Population => ("population", ""),
        Pred::BasedIn => ("headquarters city", ""),
        Pred::BornIn => ("birth year", ""),
        Pred::LivesIn => ("home city", ""),
        Pred::MemberOf => ("guild", ""),
        Pred::Elevation => return None,
        Pred::Members => ("number of members", ""),
        Pred::Height => ("height", ", in centimetres"),
    })
}

/// The forms asking `pred`, one per lead; none where it has no noun.
pub fn forms(pred: Pred) -> Vec<String> {
    let Some((noun, unit)) = noun(pred) else {
        return Vec::new();
    };
    LEADS
        .iter()
        .map(|lead| format!("{lead} {noun} of {{s}}{unit}?"))
        .collect()
}

/// Decides, question by question, whether a seen question takes a form.
pub struct Draws {
    weight: f64,
    rng: ChaCha8Rng,
}

impl Draws {
    pub fn new(world_seed: u64, weight: f64) -> Self {
        Self {
            weight,
            rng: ChaCha8Rng::seed_from_u64(world_seed ^ STREAM),
        }
    }

    /// The form to ask `pred` with, when the draw takes one. Both coins are
    /// drawn every time, so one question's wording never depends on whether
    /// another took one.
    pub fn pick(&mut self, pred: Pred) -> Option<String> {
        if self.weight <= 0.0 {
            return None;
        }
        // Most questions ask a number: at one share for both, a lead would
        // ask a name one time in six (tests/noun_questions.rs).
        let share = match pred.target() {
            Some(_) => self.weight,
            None => self.weight / NAMES_PER_NUMBER,
        };
        let (taken, which) = (
            self.rng.random_bool(share),
            self.rng.random_range(0..LEADS.len()),
        );
        forms(pred).into_iter().nth(which).filter(|_| taken)
    }
}
