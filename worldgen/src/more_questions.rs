//! Three more wordings of each predicate's question. Train asked each
//! predicate in three sentences and val in a fourth: the score on val's own
//! swung by tens of points from one epoch to the next, and fell on
//! population on one seed (experiments/date-roles, 2026-12-18). Here a share
//! of train's and test's one-hop and two-hop questions takes one of three
//! added wordings, which bring "Where" and cross frames between
//! predicates ("What height ... does {s} reach" asks an elevation or a height).
//!
//! None asks "When": it is to be answered by the whole date where a sentence
//! gives one (Franck, 2026-12-18), which is a step of its own.
//!
//! `{s}` never comes first: a chain's link starts with a small letter. No
//! added wording is val's or ood's; the guild gets no "What is the ... of"
//! (crate::what_names). val and ood never take one; 0 asks none.

use crate::model::Pred;
use rand::rngs::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

// Mixed into the world seed ("moreques" in ASCII): the wordings' own
// stream, so the main stream's draws stay as they were.
const STREAM: u64 = 0x6d6f_7265_7175_6573;

/// The words a name could spell: never drawn as a name when the wordings
/// are asked (crate::names), drawn as before otherwise.
pub const WORDS: [&str; 1] = ["large"];

/// The added wordings asking `pred`.
#[rustfmt::skip]
pub fn forms(pred: Pred) -> &'static [&'static str; 3] {
    match pred {
        Pred::FoundedIn => &[
            "In which year did {s} come into being?",
            "In which year was {s} founded?",
            "Which year saw the founding of {s}?",
        ],
        Pred::Population => &[
            "How many residents does {s} have?",
            "How large is the population of {s}?",
            "What is the number of people living in {s}?",
        ],
        Pred::BasedIn => &[
            "Where is {s} based?",
            "Where does {s} have its seat?",
            "In what city is {s} based?",
        ],
        Pred::BornIn => &[
            "In which year did {s} first see the light of day?",
            "In which year was {s} born?",
            "Which year saw the birth of {s}?",
        ],
        Pred::LivesIn => &[
            "Where does {s} live?",
            "In what city does {s} live?",
            "What city does {s} call home?",
        ],
        Pred::MemberOf => &[
            "What guild does {s} belong to?",
            "To which guild does {s} belong?",
            "Which guild counts {s} among its members?",
        ],
        Pred::Elevation => &[
            "How high does {s} lie, in metres?",
            "How many metres above sea level is {s}?",
            "What height above the sea does {s} reach, in metres?",
        ],
        Pred::Members => &[
            "How many members does {s} count?",
            "How large is the membership of {s}?",
            "How many people does {s} count as members?",
        ],
        Pred::Height => &[
            "How tall does {s} stand, in centimetres?",
            "What height does {s} reach, in centimetres?",
            "What does {s} measure, in centimetres?",
        ],
    }
}

/// Decides, question by question, whether a seen question takes one.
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

    /// The added wording to ask `pred` with, when the draw takes one.
    /// Both coins are drawn every time, so one question's wording never
    /// depends on whether another took one.
    pub fn pick(&mut self, pred: Pred) -> Option<&'static str> {
        if self.weight <= 0.0 {
            return None;
        }
        let three = forms(pred);
        let (taken, which) = (
            self.rng.random_bool(self.weight),
            self.rng.random_range(0..three.len()),
        );
        taken.then_some(three[which])
    }
}
