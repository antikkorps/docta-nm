//! Openers: words real text opens a sentence with that assert nothing
//! checkable: time words ("Still,", "At the time of writing,") and number
//! words that are not values ("In two old registers,", "In several
//! accounts,"). Vocabulary step 2 (issue #141).
//!
//! True sources and false-claim origins take one at the same odds (else an
//! opener would mark the true side of a contradiction); a copy repeats its
//! origin's claim without it. Confront reads how a copy cites its origin, and
//! no opener looks like that ("According to", "As ... reports", "... records
//! that"). None states or orders a fact
//! ("Since then") or claims agreement ("All agree"). Seen wording only, on a
//! stream of its own; 0 writes none and moves no draw.

use crate::corpus::Mention;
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

/// `text` without the opener it opens on, if any: already lowered behind it.
/// Safe at weight 0: no name spells an opener ("Still," is the only
/// one-word one, and names have at least two syllables of a vowel each).
pub fn without_opener(text: &str) -> Option<&str> {
    OPENERS.iter().find_map(|o| text.strip_prefix(o))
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
            // Names are compared lowercased (crate::names); built once per run.
            .map(|w| &*Box::leak(w.to_ascii_lowercase().into_boxed_str()))
            .collect();
        w.sort_unstable();
        w.dedup();
        w
    })
}

/// `w` behind `opener`: the word it now follows loses its capital unless it
/// is a name. A template opening on a placeholder opens on a name, unless a
/// mention was set before it: the mention lives in the text only, and its
/// own text is lowered with it so it stays a part of the sentence.
pub fn opened(opener: &str, w: Written, m: Option<Mention>) -> (Written, Option<Mention>) {
    let on_mention = opens_on_mention(&w.text);
    let keep = w.template.starts_with('{') && !on_mention;
    let lower = |s: &str| match keep {
        true => s.to_string(),
        false => crate::grammar::lower_first(s),
    };
    let m = m.map(|m| match on_mention && w.text.starts_with(&m.text) {
        true => Mention {
            text: crate::grammar::lower_first(&m.text),
            ..m
        },
        false => m,
    });
    let w = Written {
        text: format!("{opener}{}", lower(&w.text)),
        template: format!("{opener}{}", lower(&w.template)),
    };
    (w, m)
}

/// Whether `text` opens on a seen mention set before its subject ("The one
/// the gazetteers, beside X, call ...").
fn opens_on_mention(text: &str) -> bool {
    crate::mentions::wordings(Wording::Seen)
        .before
        .iter()
        .any(|b| {
            let head = b.split("{m}").next().unwrap_or("");
            let mut chars = head.chars();
            chars.next().is_some_and(|c| {
                text.starts_with(c.to_ascii_uppercase())
                    && text[c.len_utf8()..].starts_with(chars.as_str())
            })
        })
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

    /// An opener for the next sentence of a true source or a false-claim
    /// origin, or none; seen wording only, so val and ood never draw here.
    pub fn pick(&self, wording: Wording) -> Option<&'static str> {
        let mut rng = self.rng.borrow_mut();
        if wording != Wording::Seen || self.weight <= 0.0 || !rng.random_bool(self.weight) {
            return None;
        }
        OPENERS.choose(&mut *rng).copied()
    }
}
