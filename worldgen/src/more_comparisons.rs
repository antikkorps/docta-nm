//! Three more wordings of each comparison. Train asked each comparison in
//! three sentences and val in a fourth: on val's own a Read core read the
//! first option named whichever was asked, or another number about the
//! asked one (experiments/comparison-wordings, 2026-12-19). Here a share of
//! train's and test's comparisons takes one of three added wordings: the
//! names before what is compared in an indirect question, far inside a
//! sentence, and before a last "which?".
//!
//! Each keeps "{s} or {o}", which the rules know a comparison by. The
//! search reads the question's words and does not stem: what is compared
//! keeps the seen wordings' own words ("lies", "has"), and no other word
//! is one a source writes ("is it ... that" found other excerpts, and
//! fewer comparisons reached Read). Each puts at least three words
//! before the first name (val's wording has one, ood's two) and none ends,
//! from the first name on, as val's or ood's does: both must stay wordings
//! train never showed. val and ood never take one; 0 asks none.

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
            "I wonder whether {s} or {o} was founded earlier: which one?",
            "My question concerns {s} or {o}: which one was founded earlier?",
            "One was founded earlier, {s} or {o}: which?",
        ],
        Pred::Population => &[
            "I wonder whether {s} or {o} has the larger population: which one?",
            "My question concerns {s} or {o}: which one has the larger population?",
            "One has the larger population, {s} or {o}: which?",
        ],
        Pred::BornIn => &[
            "I wonder whether {s} or {o} was born earlier: which one?",
            "My question concerns {s} or {o}: which one was born earlier?",
            "One was born earlier, {s} or {o}: who?",
        ],
        Pred::Elevation => &[
            "I wonder whether {s} or {o} lies higher: which one?",
            "My question concerns {s} or {o}: which one lies higher?",
            "One lies higher, {s} or {o}: which?",
        ],
        Pred::Members => &[
            "I wonder whether {s} or {o} has more members: which one?",
            "My question concerns {s} or {o}: which one has more members?",
            "One has more members, {s} or {o}: which?",
        ],
        Pred::Height => &[
            "I wonder whether {s} or {o} is taller: which one?",
            "My question concerns {s} or {o}: which one is taller?",
            "One is taller, {s} or {o}: who?",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weight_zero_never_picks_and_weight_one_always_does() {
        let (mut none, mut all) = (Draws::new(7, 0.0), Draws::new(7, 1.0));
        for _ in 0..50 {
            assert!(none.pick(Pred::Height).is_none());
            assert!(all.pick(Pred::Height).is_some());
            assert!(all.pick(Pred::LivesIn).is_none(), "nothing to compare");
        }
    }

    /// The wording is drawn even when it is not taken: what a comparison
    /// takes never depends on whether an earlier one took a wording.
    #[test]
    fn a_turn_taken_at_two_weights_takes_the_same_wording() {
        // Not weight 1: a coin that always falls one way draws nothing.
        let (mut half, mut most) = (Draws::new(7, 0.5), Draws::new(7, 0.9));
        let mut both = 0;
        for _ in 0..80 {
            if let (Some(h), Some(m)) = (half.pick(Pred::Height), most.pick(Pred::Height)) {
                both += 1;
                assert_eq!(h, m);
            }
        }
        assert!(both >= 20, "{both} of 80");
    }
}
