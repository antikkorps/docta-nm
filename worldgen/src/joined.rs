//! Joined sentences: two adjacent sentences of a true source written as one
//! ("Varnelle was founded in 1432, and it lies at 300 metres."), so the core
//! meets the joining words real text is full of (vocabulary step 4,
//! docs/design-joined-sentences.md). A joiner asserts nothing checkable.
//!
//! Each fact keeps its own clause as its template; its phrasing's `joined`
//! names the other fact and the joiner. Only true sources join: a
//! false-claim origin holds one sentence. Seen wording only, on a stream of
//! its own; 0 writes none and moves no draw.

use crate::corpus::{Joined, Mention, Phrasing};
use crate::split::Wording;
use crate::templates::Written;
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::cell::RefCell;

/// The world's stream is 1, mentions' 2, frames' 3, common forms' 4,
/// openers' 5, hedges' 6.
const STREAM: u64 = 7;

pub const JOINERS: [&str; 4] = [", and ", ", but ", ", while ", ", whereas "];

/// The joiner words a name could spell (names have two vowels or more, so
/// "and" and "but" never are one): never drawn as a name when sentences are
/// joined (crate::names), drawn as before otherwise.
pub const WORDS: [&str; 2] = ["while", "whereas"];

/// One sentence of a source as written, with the fact it states.
pub struct Unit {
    pub fact: String,
    pub written: Written,
    pub mention: Option<Mention>,
}

/// The source's text, one entry per sentence (joined or not), and its
/// phrasings in fact order.
pub fn join(units: Vec<Unit>, draws: &JoinDraws, wording: Wording) -> (Vec<String>, Vec<Phrasing>) {
    let (mut texts, mut phrasings) = (Vec::new(), Vec::new());
    let mut rest = units.into_iter().peekable();
    while let Some(a) = rest.next() {
        let joiner = match rest.peek() {
            Some(_) => draws.pick(wording),
            None => None,
        };
        match joiner {
            Some(j) => {
                let b = rest.next().expect("peeked");
                let (text, pa, pb) = joined(a, b, j);
                texts.push(text);
                phrasings.extend([pa, pb]);
            }
            None => {
                texts.push(a.written.text.clone());
                phrasings.push(phrasing(a, None));
            }
        }
    }
    (texts, phrasings)
}

/// `a` and `b` as one sentence: `a` loses its full stop, `b` its capital
/// unless it opens on a name (as behind an opener, crate::openers::opened).
fn joined(a: Unit, b: Unit, joiner: &'static str) -> (String, Phrasing, Phrasing) {
    let stem = a.written.text.strip_suffix('.').unwrap_or(&a.written.text);
    let template = b.written.template.clone();
    let (lowered, mention) = crate::openers::opened("", b.written, b.mention);
    let text = format!("{stem}{joiner}{}", lowered.text);
    let link = |with: &str| Joined {
        with: with.to_string(),
        joiner: joiner.to_string(),
    };
    let (fa, fb) = (a.fact.clone(), b.fact.clone());
    let pa = phrasing(a, Some(link(&fb)));
    let pb = Phrasing {
        fact: fb,
        template,
        mention,
        joined: Some(link(&fa)),
    };
    (text, pa, pb)
}

fn phrasing(u: Unit, joined: Option<Joined>) -> Phrasing {
    Phrasing {
        fact: u.fact,
        template: u.written.template,
        mention: u.mention,
        joined,
    }
}

/// `text` with every join undone: each joiner back to a full stop, the word
/// after it capitalised again. Exact because no joiner word is a template
/// word (worldgen/tests/joined.rs).
pub fn unjoined(text: &str) -> String {
    let mut out = text.to_string();
    for j in JOINERS {
        while let Some(at) = out.find(j) {
            let rest = crate::grammar::upper_first(&out[at + j.len()..]);
            out = format!("{}. {rest}", &out[..at]);
        }
    }
    out
}

/// The joins' own draws.
pub struct JoinDraws {
    weight: f64,
    rng: RefCell<ChaCha8Rng>,
}

impl JoinDraws {
    pub fn new(world_seed: u64, weight: f64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(world_seed);
        rng.set_stream(STREAM);
        Self {
            weight,
            rng: RefCell::new(rng),
        }
    }

    /// A joiner for the next pair of adjacent sentences, or none; seen
    /// wording only, so val and ood never draw here.
    pub fn pick(&self, wording: Wording) -> Option<&'static str> {
        let mut rng = self.rng.borrow_mut();
        if wording != Wording::Seen || self.weight <= 0.0 || !rng.random_bool(self.weight) {
            return None;
        }
        JOINERS.choose(&mut *rng).copied()
    }
}
