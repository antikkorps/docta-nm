//! The mentions' own random stream. Drawn from the world's stream, their rate
//! (even zero: `random_bool(0.0)` still draws) shifted every later draw, so
//! worlds with and without mentions differed everywhere. Here a rate changes
//! nothing but the mentions (docs/design-sentence-structures.md).

use crate::corpus::Mention;
use crate::mentions::{self, Said};
use crate::model::World;
use crate::split::Wording;
use crate::templates::Written;
use rand::rngs::ChaCha8Rng;
use rand::{RngExt, SeedableRng};
use std::cell::RefCell;

/// The world's own stream is 1 (crate::corpus::build).
const STREAM: u64 = 2;

pub struct Draws {
    rate: f64,
    rng: RefCell<ChaCha8Rng>,
}

impl Draws {
    pub fn new(world_seed: u64, rate: f64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(world_seed);
        rng.set_stream(STREAM);
        Self {
            rate,
            rng: RefCell::new(rng),
        }
    }

    /// Whether the next sentence names a second entity.
    pub fn happens(&self) -> bool {
        self.rate > 0.0 && self.rng.borrow_mut().random_bool(self.rate)
    }

    /// crate::mentions::add, on this stream.
    pub fn add(
        &self,
        world: &World,
        said: Said,
        w: Written,
        names: (&str, &str),
        wording: Wording,
    ) -> (Written, Option<Mention>) {
        mentions::add(world, said, w, names, wording, &mut *self.rng.borrow_mut())
    }

    /// crate::mentions::after_pronoun, on this stream.
    pub fn after_pronoun(
        &self,
        world: &World,
        said: Said,
        at: (Written, Option<usize>),
        names: (&str, &str),
        wording: Wording,
    ) -> (Written, Option<Mention>) {
        mentions::after_pronoun(world, said, at, names, wording, &mut *self.rng.borrow_mut())
    }
}
