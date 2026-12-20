//! The draws of a family of clauses (shared frames, common forms, verbal
//! forms, added clauses): whether the next sentence takes one, and which.
//! Each family draws on a stream of its own, for every sentence, taken or
//! not: no family's weight moves another's share or draws.

use crate::model::Pred;
use crate::pronouns::{Pronoun, variant};
use crate::split::Wording;
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::cell::RefCell;

/// What a family writes for a relation.
#[derive(Clone, Copy)]
pub enum Family {
    /// Its clauses, each in every form: one is drawn among them all.
    Flat(fn(Pred) -> Vec<String>),
    /// The same clause by clause (crate::more_clauses): a clause is drawn
    /// first, then one of its forms, so a clause with few forms is written
    /// as often as any other.
    ByClause(fn(Pred) -> Vec<Vec<String>>),
}

impl Family {
    fn clauses(self, pred: Pred) -> Vec<Vec<String>> {
        match self {
            Family::Flat(all) => vec![all(pred)],
            Family::ByClause(each) => each(pred),
        }
    }
}

pub struct FrameDraws {
    /// The wording these draws write for; any other draws nothing.
    wording: Wording,
    weight: f64,
    family: Family,
    rng: RefCell<ChaCha8Rng>,
}

impl FrameDraws {
    /// The shared frames' draws.
    pub fn new(world_seed: u64, weight: f64) -> Self {
        let frames = crate::shared_frames::clauses;
        Self::of(world_seed, weight, crate::shared_frames::STREAM, frames)
    }

    /// Draws over another family (crate::common_forms), on a stream of its
    /// own so neither family moves the other's draws.
    pub fn of(world_seed: u64, weight: f64, stream: u64, family: fn(Pred) -> Vec<String>) -> Self {
        Self::over(world_seed, weight, stream, Family::Flat(family))
    }

    pub fn over(world_seed: u64, weight: f64, stream: u64, family: Family) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(world_seed);
        rng.set_stream(stream);
        Self {
            wording: Wording::Seen,
            weight,
            family,
            rng: RefCell::new(rng),
        }
    }

    /// These draws for a family val or ood writes in its own held-out forms
    /// (crate::verbal_forms): `wording`'s worlds draw, no other does.
    pub fn held(self, wording: Wording) -> Self {
        Self { wording, ..self }
    }

    /// A clause for the next sentence stating `pred`, or none. Only worlds
    /// of these draws' wording draw: the seen one for every family, so val
    /// and ood take no seen frame, except a family made for them (`held`).
    pub fn pick(&self, pred: Pred, wording: Wording) -> Option<String> {
        let mut rng = self.rng.borrow_mut();
        if wording != self.wording || self.weight <= 0.0 || !rng.random_bool(self.weight) {
            return None;
        }
        among(&self.family.clauses(pred), |_| true, &mut rng)
    }

    /// Another of `pred`'s clauses, one `p` can say: a sentence drawn by
    /// pronoun keeps it whatever clause it drew. None if no clause takes one.
    pub fn pick_with(&self, pred: Pred, p: Pronoun) -> Option<String> {
        let says = |c: &String| variant(c, p).is_some();
        among(&self.family.clauses(pred), says, &mut self.rng.borrow_mut())
    }
}

/// A clause among those with a form `keep` takes, then one such form of it.
fn among(
    clauses: &[Vec<String>],
    keep: impl Fn(&String) -> bool,
    rng: &mut ChaCha8Rng,
) -> Option<String> {
    let kept: Vec<Vec<&String>> = clauses
        .iter()
        .map(|forms| forms.iter().filter(|f| keep(f)).collect())
        .filter(|forms: &Vec<&String>| !forms.is_empty())
        .collect();
    // A family written flat has one group: no draw is spent choosing it,
    // so its sentences are drawn as before the groups existed.
    let forms = if kept.len() == 1 {
        kept.first()?
    } else {
        kept.choose(rng)?
    };
    forms.choose(rng).map(|f| (*f).clone())
}
