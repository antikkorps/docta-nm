//! Three more wordings of each comparison. Train asked each comparison in
//! three sentences and val in a fourth: val's own fell to the level of a
//! coin on four seeds of five, at one epoch or another
//! (experiments/question-wordings, 2026-12-19). Here a share of train's and
//! test's comparisons takes one of three added wordings, which put the two
//! names inside the sentence and after an order ("Compare").
//!
//! None starts with val's "Of" or ood's "Which of". val and ood never take
//! one; 0 asks none.

use crate::model::Pred;
use rand::rngs::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

// Mixed into the world seed ("morecomp" in ASCII): the wordings' own
// stream, so the main stream's and the seen wordings' draws stay as they were.
const STREAM: u64 = 0x6d6f_7265_636f_6d70;

/// The words a name could spell: never drawn as a name when the wordings
/// are asked (crate::names), drawn as before otherwise.
pub const WORDS: [&str; 0] = [];

/// The added wordings comparing by `pred`; `None` where nothing is compared.
#[rustfmt::skip]
pub fn forms(pred: Pred) -> Option<&'static [&'static str; 3]> {
    Some(match pred {
        Pred::FoundedIn => &[
            "Was {s} or {o} founded earlier?",
            "Is it {s} or {o} that was founded earlier?",
            "Compare {s} and {o}: which was founded earlier?",
        ],
        Pred::Population => &[
            "Does {s} or {o} have the larger population?",
            "Is it {s} or {o} that has the larger population?",
            "Compare {s} and {o}: which has the larger population?",
        ],
        Pred::BornIn => &[
            "Was {s} or {o} born earlier?",
            "Is it {s} or {o} that was born earlier?",
            "Compare {s} and {o}: who was born earlier?",
        ],
        Pred::Elevation => &[
            "Does {s} or {o} lie higher?",
            "Is it {s} or {o} that lies higher?",
            "Compare {s} and {o}: which lies higher?",
        ],
        Pred::Members => &[
            "Does {s} or {o} have more members?",
            "Is it {s} or {o} that has more members?",
            "Compare {s} and {o}: which has more members?",
        ],
        Pred::Height => &[
            "Is {s} or {o} taller?",
            "Is it {s} or {o} that is taller?",
            "Compare {s} and {o}: who is taller?",
        ],
        Pred::BasedIn | Pred::LivesIn | Pred::MemberOf => return None,
    })
}

/// Decides, comparison by comparison, whether a seen one takes a wording.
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

    /// The added wording to compare by `pred` with, when the draw takes one.
    /// Both coins are drawn every time, so one comparison's wording never
    /// depends on whether another took one.
    pub fn pick(&mut self, pred: Pred) -> Option<&'static str> {
        if self.weight <= 0.0 {
            return None;
        }
        let three = forms(pred)?;
        let (taken, which) = (
            self.rng.random_bool(self.weight),
            self.rng.random_range(0..three.len()),
        );
        taken.then_some(three[which])
    }
}
