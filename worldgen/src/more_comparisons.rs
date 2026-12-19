//! Three more wordings of each comparison. Train asked each comparison in
//! three sentences and val in a fourth: on val's own a Read core read the
//! first option named whichever was asked, or another number about the
//! asked one (experiments/comparison-wordings, 2026-12-19). Here a share of
//! train's and test's comparisons takes one of three added wordings: the
//! names inside what is compared ("was {s} or {o} founded"), fenced by
//! commas after "Which was it", and before a last "which?".
//!
//! Each keeps "{s} or {o}", which the rules know a comparison by, and puts
//! at least three words before the first name: val's wording has one, ood's
//! two, and both must stay places train never showed. val and ood never
//! take one; 0 asks none.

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
            "Tell me: was {s} or {o} founded earlier?",
            "Which was it, {s} or {o}, that was founded earlier?",
            "One was founded earlier, {s} or {o}: which?",
        ],
        Pred::Population => &[
            "Tell me: does {s} or {o} have the larger population?",
            "Which is it, {s} or {o}, that has the larger population?",
            "One has the larger population, {s} or {o}: which?",
        ],
        Pred::BornIn => &[
            "Tell me: was {s} or {o} born earlier?",
            "Who was it, {s} or {o}, that was born earlier?",
            "One was born earlier, {s} or {o}: who?",
        ],
        Pred::Elevation => &[
            "Tell me: does {s} or {o} lie higher?",
            "Which is it, {s} or {o}, that lies higher?",
            "One lies higher, {s} or {o}: which?",
        ],
        Pred::Members => &[
            "Tell me: does {s} or {o} have more members?",
            "Which is it, {s} or {o}, that has more members?",
            "One has more members, {s} or {o}: which?",
        ],
        Pred::Height => &[
            "Tell me: is {s} or {o} taller?",
            "Who is it, {s} or {o}, that is taller?",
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

    /// One comparison's wording never depends on whether another took one.
    #[test]
    fn every_pick_draws_both_coins() {
        let (mut a, mut b) = (Draws::new(7, 0.5), Draws::new(7, 0.5));
        let first: Vec<_> = (0..40).map(|_| a.pick(Pred::Height)).collect();
        assert!(first.iter().any(Option::is_some) && first.iter().any(Option::is_none));
        // The same stream asked about another predicate takes at the same turns.
        for taken in first {
            assert_eq!(b.pick(Pred::Elevation).is_some(), taken.is_some());
        }
    }
}
