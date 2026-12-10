//! Common forms: sentences built on words real text is full of and the
//! templates never wrote (possessive "'s", "there is", reported forms), each
//! for several predicates, so the core meets those words before real text
//! (vocabulary step 1; issue #133, session draft DESIGN-vocabulary).
//!
//! As the shared frames: seen wording only (val and ood stay as they were),
//! on a stream of their own, and 0 writes none and moves no draw. A frame
//! drawn for a sentence keeps it; a common form takes only the others.

use crate::grammar::with_pronouns;
use crate::model::Pred;
use crate::shared_frames::{Frame, FrameDraws, clauses_in};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// The world's stream is 1, the mentions' 2, the frames' 3.
const STREAM: u64 = 4;

const NUMERIC: &[Pred] = &[
    Pred::FoundedIn,
    Pred::Population,
    Pred::Elevation,
    Pred::Members,
    Pred::BornIn,
    Pred::Height,
];

/// No form says "the N of {s} is {o}" or "its N is {o}": that is val's own
/// clause for some predicates (and its pronoun form), which val must keep
/// unseen; "is listed as" keeps the possessive clear of it.
pub const FORMS: [Frame; 4] = [
    Frame {
        template: "{s}'s {n} is listed as {o}.",
        preds: &Pred::ALL,
    },
    Frame {
        template: "There is {a} {n} of {o} on record for {s}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} is reported to have {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} has been considered to have {a} {n} of {o}.",
        preds: NUMERIC,
    },
];

/// Every common form `pred` takes, with each of its nouns.
pub fn clauses(pred: Pred) -> Vec<String> {
    FORMS
        .iter()
        .filter(|f| f.preds.contains(&pred))
        .flat_map(|f| clauses_in(f, pred))
        .collect()
}

/// Every form `pred`'s common forms are written in, named and by pronoun.
pub fn forms(pred: Pred) -> Vec<String> {
    with_pronouns(pred, clauses(pred))
}

/// Whether `template` is one of a common form's forms.
pub fn is_common(template: &str) -> bool {
    static ALL: OnceLock<BTreeSet<String>> = OnceLock::new();
    ALL.get_or_init(|| Pred::ALL.into_iter().flat_map(forms).collect())
        .contains(template)
}

/// Words the forms write that a name could spell ("There"): never drawn as
/// a name when the forms are written, and still drawn when they are not, so
/// a run at weight 0 keeps every world it had.
pub const WORDS: &[&str] = &["there"];

pub fn excluded_names(weight: f64) -> &'static [&'static str] {
    if weight > 0.0 { WORDS } else { &[] }
}

/// The common forms' own draws.
pub fn draws(world_seed: u64, weight: f64) -> FrameDraws {
    FrameDraws::of(world_seed, weight, STREAM, clauses)
}
