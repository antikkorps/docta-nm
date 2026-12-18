//! "What is the ... of {s}?" asking a name. Every seen question starting with
//! "What" asked a number, so the cores answered val's own "What is the guild
//! of {s}?" with a year (experiments/dates-verbal, 2026-12-17). Here a share
//! of train's and test's questions about a city asks it with "What". The
//! guild keeps none: val's question stays a wording train never saw.

use crate::model::Pred;
use rand::rngs::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

// Mixed into the world seed: the form's own stream, so the main stream's
// draws stay as they were and weight 0 moves no byte.
const STREAM: u64 = 0x7768_6174_6e61_6d65;

/// The seen "What" question asking `pred`'s name, where there is one.
pub fn form(pred: Pred) -> Option<&'static str> {
    match pred {
        Pred::LivesIn => Some("What is the home city of {s}?"),
        Pred::BasedIn => Some("What is the headquarters city of {s}?"),
        _ => None,
    }
}

/// Decides, question by question, whether a seen question takes its form.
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

    /// The form to ask `pred` with, when it has one and the draw takes it.
    pub fn pick(&mut self, pred: Pred) -> Option<&'static str> {
        let form = form(pred)?;
        (self.weight > 0.0 && self.rng.random_bool(self.weight)).then_some(form)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_two_city_links_have_a_form() {
        let with: Vec<Pred> = Pred::ALL
            .into_iter()
            .filter(|p| form(*p).is_some())
            .collect();
        assert_eq!(with, [Pred::BasedIn, Pred::LivesIn]);
    }

    /// The question writer asks this stream for chains too
    /// (crate::questions `reworded`): it draws nothing there, and no chain
    /// takes a form, only while no seen chain ends on a predicate with one.
    #[test]
    fn no_seen_chain_ends_on_a_predicate_with_a_form() {
        use crate::questions::HELD_OUT_CHAINS;
        for first in Pred::ALL {
            let Some(kind) = first.target() else { continue };
            for second in kind.preds() {
                let seen = !HELD_OUT_CHAINS.contains(&(first, *second));
                assert!(
                    !seen || form(*second).is_none(),
                    "{first:?} then {second:?}"
                );
            }
        }
    }

    #[test]
    fn weight_zero_never_picks_and_weight_one_always_does() {
        let (mut off, mut on) = (Draws::new(7, 0.0), Draws::new(7, 1.0));
        for _ in 0..50 {
            assert_eq!(off.pick(Pred::LivesIn), None);
            assert_eq!(on.pick(Pred::LivesIn), form(Pred::LivesIn));
            assert_eq!(on.pick(Pred::MemberOf), None);
        }
    }
}
