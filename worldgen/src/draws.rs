//! Weighted draws on a stream of their own: the openers', the hedges' and
//! the joiners'. Each step picks one of its items for a share of the seen
//! sentences; its own stream means a weight of 0 moves no other draw.

use crate::split::Wording;
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::cell::RefCell;

pub struct WeightedDraws {
    items: &'static [&'static str],
    weight: f64,
    rng: RefCell<ChaCha8Rng>,
}

impl WeightedDraws {
    /// The world's stream is 1, mentions' 2, frames' 3, common forms' 4; each
    /// user of this type names its own after those.
    pub fn new(world_seed: u64, stream: u64, weight: f64, items: &'static [&'static str]) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(world_seed);
        rng.set_stream(stream);
        Self {
            items,
            weight,
            rng: RefCell::new(rng),
        }
    }

    /// An item for the next candidate, or none; seen wording only, so val and
    /// ood never draw here.
    pub fn pick(&self, wording: Wording) -> Option<&'static str> {
        let mut rng = self.rng.borrow_mut();
        if wording != Wording::Seen || self.weight <= 0.0 || !rng.random_bool(self.weight) {
            return None;
        }
        self.items.choose(&mut *rng).copied()
    }
}
