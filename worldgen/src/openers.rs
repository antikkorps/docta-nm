//! Openers: words real text opens a sentence with that assert nothing
//! checkable: time words ("Still,", "At the time of writing,") and number
//! words that are not values ("In two old registers,", "In several
//! accounts,"). Vocabulary step 2 (issue #141).
//!
//! Only true sources take one, never a copy or a false claim: Confront reads
//! how a copy cites its origin, and no opener looks like that ("According
//! to", "As ... reports", "... records that"). None states or orders a fact
//! ("Since then") or claims agreement ("All agree"). Seen wording only, on a
//! stream of its own; 0 writes none and moves no draw.

use crate::split::Wording;
use crate::templates::Written;
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::cell::RefCell;
use std::sync::OnceLock;

/// The world's stream is 1, mentions' 2, frames' 3, common forms' 4.
const STREAM: u64 = 5;

pub const OPENERS: [&str; 11] = [
    "Then as now, ",
    "Still, ",
    "Once again, ",
    "At the time of writing, ",
    "As in other parts of the region, ",
    "Even today, ",
    "In two old registers, ",
    "In several accounts, ",
    "On a second reading of the archives, ",
    "In each guide to the region, ",
    "In another old ledger, ",
];

/// Whether `template` opens with one of the openers.
pub fn is_opened(template: &str) -> bool {
    OPENERS.iter().any(|o| template.starts_with(o))
}

/// The words the openers write that a name could spell: never drawn as a
/// name when openers are written (crate::names), drawn as before otherwise.
pub fn words() -> &'static [&'static str] {
    static WORDS: OnceLock<Vec<&'static str>> = OnceLock::new();
    WORDS.get_or_init(|| {
        let mut w: Vec<&'static str> = OPENERS
            .iter()
            .flat_map(|o| o.split(|c: char| !c.is_ascii_alphabetic()))
            .filter(|w| w.len() >= 4)
            .collect();
        w.sort_unstable();
        w.dedup();
        w
    })
}

/// `w` behind `opener`: the word it now follows loses its capital unless it
/// is a name (a template opening on a placeholder opens on a name).
pub fn opened(opener: &str, w: Written) -> Written {
    let keep = w.template.starts_with('{');
    let lower = |s: &str| match keep {
        true => s.to_string(),
        false => crate::grammar::lower_first(s),
    };
    Written {
        text: format!("{opener}{}", lower(&w.text)),
        template: format!("{opener}{}", lower(&w.template)),
    }
}

/// The openers' own draws.
pub struct OpenerDraws {
    weight: f64,
    rng: RefCell<ChaCha8Rng>,
}

impl OpenerDraws {
    pub fn new(world_seed: u64, weight: f64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(world_seed);
        rng.set_stream(STREAM);
        Self {
            weight,
            rng: RefCell::new(rng),
        }
    }

    /// An opener for the next sentence of a true source, or none; seen
    /// wording only, so val and ood never draw here.
    pub fn pick(&self, wording: Wording) -> Option<&'static str> {
        let mut rng = self.rng.borrow_mut();
        if wording != Wording::Seen || self.weight <= 0.0 || !rng.random_bool(self.weight) {
            return None;
        }
        OPENERS.choose(&mut *rng).copied()
    }
}
