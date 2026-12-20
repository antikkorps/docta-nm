//! Shared frames: generic sentences whose carrier noun is a slot ("For {s},
//! the founding year is {o}."), each written for several predicates of one
//! entity kind. In train a structure used to name its predicate, so a core
//! could tell a sentence's fact from its shape alone; in these frames only
//! the carrier noun (and unit) tells it (docs/design-sentence-structures.md).
//!
//! A frame takes a pronoun where the pronoun grammar finds one natural
//! ("Records put its population at 5210."), never "For it, ...".
//!
//! Seen wording only: val and ood draw nothing here and stay as they were.
//! The draw has its own stream, so worlds, facts and questions do not move.

use crate::grammar::with_pronouns;
use crate::model::Pred;
use crate::pronouns::{Pronoun, variant};
use crate::split::Wording;
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Share of seen sentences written in a frame; tuned once on a trial
/// generation (`--frame-weight`).
pub const WEIGHT: f64 = 0.25;

/// The world's stream is 1 (crate::corpus::build), the mentions' 2.
const STREAM: u64 = 3;

pub struct Frame {
    /// `{n}` the carrier noun, `{a}` its article.
    pub template: &'static str,
    pub preds: &'static [Pred],
}

const NUMERIC: &[Pred] = &[
    Pred::FoundedIn,
    Pred::Population,
    Pred::Elevation,
    Pred::Members,
    Pred::BornIn,
    Pred::Height,
];

/// Left out where a frame would come near a val or ood clause, or serve one
/// predicate alone of a kind (guilds in the second, people in the last).
pub const FRAMES: [Frame; 5] = [
    Frame {
        template: "For {s}, the {n} is {o}.",
        preds: &Pred::ALL,
    },
    Frame {
        template: "{s} is listed with {a} {n} of {o}.",
        preds: &[
            Pred::Population,
            Pred::Elevation,
            Pred::BornIn,
            Pred::Height,
        ],
    },
    Frame {
        template: "Records put the {n} of {s} at {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "As far as {s} goes, the {n} is {o}.",
        preds: &Pred::ALL,
    },
    Frame {
        template: "{o} is on record as the {n} of {s}.",
        preds: &[
            Pred::FoundedIn,
            Pred::Population,
            Pred::Elevation,
            Pred::Members,
            Pred::BasedIn,
        ],
    },
];

/// Two nouns where train already writes a synonym: one noun per predicate
/// would be a keyword to spot, not a word to read.
pub(crate) fn nouns(pred: Pred) -> &'static [&'static str] {
    match pred {
        Pred::FoundedIn => &["founding year"],
        Pred::Population => &["population", "headcount"],
        Pred::Elevation => &["elevation", "altitude"],
        Pred::Members => &["membership"],
        Pred::BornIn => &["birth year"],
        Pred::Height => &["height"],
        Pred::LivesIn => &["home"],
        Pred::MemberOf => &["guild"],
        Pred::BasedIn => &["seat"],
    }
}

/// A unit names the quantity, as a carrier noun does.
pub(crate) fn unit(pred: Pred) -> Option<&'static str> {
    match pred {
        Pred::Elevation => Some("metres"),
        Pred::Height => Some("centimetres"),
        _ => None,
    }
}

/// Every frame `pred` takes, with each of its nouns.
pub fn clauses(pred: Pred) -> Vec<String> {
    FRAMES
        .iter()
        .filter(|f| f.preds.contains(&pred))
        .flat_map(|f| clauses_in(f, pred))
        .collect()
}

/// `frame` written for `pred`, once per noun.
pub(crate) fn clauses_in(frame: &Frame, pred: Pred) -> Vec<String> {
    let value = unit(pred).map_or("{o}".to_string(), |u| format!("{{o}} {u}"));
    nouns(pred)
        .iter()
        .map(|n| {
            let article = if n.starts_with(['a', 'e', 'i', 'o', 'u']) {
                "an"
            } else {
                "a"
            };
            frame
                .template
                .replace("{a}", article)
                .replace("{n}", n)
                .replace("{o}", &value)
        })
        .collect()
}

/// The frame `template` was written in, for a sentence stating `pred`.
pub fn frame_of(pred: Pred, template: &str) -> Option<&'static Frame> {
    FRAMES.iter().find(|f| {
        f.preds.contains(&pred)
            && with_pronouns(pred, clauses_in(f, pred))
                .iter()
                .any(|c| c == template)
    })
}

/// Every form `pred`'s frames are written in: named, and by pronoun where
/// the pronoun grammar finds one natural (never "For it, ...").
pub fn frame_forms(pred: Pred) -> Vec<String> {
    with_pronouns(pred, clauses(pred))
}

/// Whether `template` is one of a frame's forms.
pub fn is_shared(template: &str) -> bool {
    static ALL: OnceLock<BTreeSet<String>> = OnceLock::new();
    ALL.get_or_init(|| Pred::ALL.into_iter().flat_map(frame_forms).collect())
        .contains(template)
}

/// `clause`'s structure: lowercased, `pred`'s nouns and unit as N, any
/// article "a", for comparing it with a held-out clause's (tests).
pub fn key(pred: Pred, clause: &str) -> String {
    let mut k = clause.to_lowercase();
    for word in nouns(pred).iter().chain(unit(pred).iter()) {
        k = k.replace(word, "N");
    }
    k.replace(" an N", " a N")
}

/// A family's clauses for a relation, each in every form; and the same,
/// clause by clause.
pub type Family = fn(Pred) -> Vec<String>;
pub type ByClause = fn(Pred) -> Vec<Vec<String>>;

/// The frames' own draws.
pub struct FrameDraws {
    /// The wording these draws write for; any other draws nothing.
    wording: Wording,
    weight: f64,
    family: fn(Pred) -> Vec<String>,
    /// Draw a clause first, then one of its forms (`by_clause`).
    clauses: Option<ByClause>,
    rng: RefCell<ChaCha8Rng>,
}

impl FrameDraws {
    pub fn new(world_seed: u64, weight: f64) -> Self {
        Self::of(world_seed, weight, STREAM, clauses)
    }

    /// Draws over another family of shared clauses (crate::common_forms),
    /// on a stream of its own so neither family moves the other's draws.
    pub fn of(world_seed: u64, weight: f64, stream: u64, family: fn(Pred) -> Vec<String>) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(world_seed);
        rng.set_stream(stream);
        Self {
            wording: Wording::Seen,
            weight,
            family,
            clauses: None,
            rng: RefCell::new(rng),
        }
    }

    /// These draws over clauses of unequal numbers of forms
    /// (crate::more_clauses): a clause is drawn first, then one of its
    /// forms, so a clause with few forms is written as often as any other.
    pub fn by_clause(self, clauses: ByClause) -> Self {
        Self {
            clauses: Some(clauses),
            ..self
        }
    }

    /// These draws for a family val or ood writes in its own held-out forms
    /// (crate::verbal_forms): `wording`'s worlds draw, no other does.
    pub fn held(self, wording: Wording) -> Self {
        Self { wording, ..self }
    }

    /// A frame for the next sentence stating `pred`, or none. Only worlds of
    /// these draws' wording draw: the seen one for every family, so val and
    /// ood take no seen frame, except a family made for them (`held`).
    pub fn pick(&self, pred: Pred, wording: Wording) -> Option<String> {
        let mut rng = self.rng.borrow_mut();
        if wording != self.wording || self.weight <= 0.0 || !rng.random_bool(self.weight) {
            return None;
        }
        match self.clauses {
            Some(clauses) => among(&clauses(pred), |_| true, &mut rng),
            None => (self.family)(pred).choose(&mut *rng).cloned(),
        }
    }

    /// Another of `pred`'s frames, one `p` can say: a sentence drawn by
    /// pronoun keeps it whatever frame it drew. None if no frame takes one.
    pub fn pick_with(&self, pred: Pred, p: Pronoun) -> Option<String> {
        if let Some(clauses) = self.clauses {
            let says = |c: &String| variant(c, p).is_some();
            return among(&clauses(pred), says, &mut self.rng.borrow_mut());
        }
        let takes: Vec<String> = (self.family)(pred)
            .into_iter()
            .filter(|c| variant(c, p).is_some())
            .collect();
        takes.choose(&mut *self.rng.borrow_mut()).cloned()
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
    let forms = kept.choose(rng)?;
    forms.choose(rng).map(|f| (*f).clone())
}
