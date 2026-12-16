//! Verbal forms: sentences built on the verb forms real text is full of and
//! the templates never wrote ("be", the modals, "do", "made", "used",
//! "given", "having"), each for several predicates (vocabulary step 5: the
//! missing words the legal, finance and novel corpora share most).
//!
//! "May", "might" and "could" weaken a claim as a hedge does a number
//! (crate::hedges): the sentence still states the fact, so Evaluate says
//! enough and Read points at the value.
//!
//! Unlike the earlier steps' forms, val and ood write verbal forms too, each
//! its own: the seen structures with a modal train never pairs them with
//! ("will be listed as", "could be given as"). Seen forms alone would show
//! that nothing broke, never that a modal was read: a core that learned each
//! seen sentence whole fails these, one that learned the words reads them.
//!
//! On a stream of their own, and 0 writes none and moves no draw. A frame or
//! a common form drawn for a sentence keeps it; a verbal form takes only the
//! others.

use crate::grammar::with_pronouns;
use crate::model::Pred;
use crate::shared_frames::{Frame, FrameDraws, clauses_in};
use crate::split::Wording;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// The world's stream is 1, mentions' 2, frames' 3, common forms' 4,
/// openers' 5, hedges' 6, joiners' 7.
const STREAM: u64 = 8;

const NUMERIC: &[Pred] = &[
    Pred::FoundedIn,
    Pred::Population,
    Pred::Elevation,
    Pred::Members,
    Pred::BornIn,
    Pred::Height,
];

/// The predicates a form naming the value first is written for: "{o} is the
/// N of {s}." is val's or ood's clause for a person's home and guild, so no
/// form comes near it for those two.
const VALUE_FIRST: &[Pred] = &[
    Pred::FoundedIn,
    Pred::Population,
    Pred::Elevation,
    Pred::Members,
    Pred::BasedIn,
];

/// Every form opens on a slot or on "Records", which the shared frames
/// already open with: no new word a name could spell.
pub const FORMS: [Frame; 10] = [
    Frame {
        template: "{o} may be given as the {n} of {s}.",
        preds: VALUE_FIRST,
    },
    Frame {
        template: "{o} can be listed as the {n} of {s}.",
        preds: VALUE_FIRST,
    },
    Frame {
        template: "{o} should be used as the {n} of {s}.",
        preds: VALUE_FIRST,
    },
    Frame {
        template: "{s} will be listed with {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} could have {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} might be listed with {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "Records do put the {n} of {s} at {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} is on record as having {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "Records made for {s} give {a} {n} of {o}.",
        preds: NUMERIC,
    },
    // A person's home and guild, the links a chain follows, meet a modal too.
    Frame {
        template: "{s} may be listed with {o} as the {n}.",
        preds: &[Pred::LivesIn, Pred::MemberOf],
    },
];

/// A person's home and guild.
const LINKS: &[Pred] = &[Pred::LivesIn, Pred::MemberOf];

/// val's own: a seen structure with a modal train writes in another.
pub const VAL_FORMS: [Frame; 4] = [
    Frame {
        template: "{o} will be listed as the {n} of {s}.",
        preds: VALUE_FIRST,
    },
    Frame {
        template: "{s} can be listed with {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} may have {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} can be listed with {o} as the {n}.",
        preds: LINKS,
    },
];

/// ood's own, sealed: pairings neither train nor val writes.
pub const OOD_FORMS: [Frame; 4] = [
    Frame {
        template: "{o} could be given as the {n} of {s}.",
        preds: VALUE_FIRST,
    },
    Frame {
        template: "{s} should be listed with {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} might have {a} {n} of {o}.",
        preds: NUMERIC,
    },
    Frame {
        template: "{s} should be listed with {o} as the {n}.",
        preds: LINKS,
    },
];

/// The forms `wording` writes.
pub fn forms_of(wording: Wording) -> &'static [Frame] {
    match wording {
        Wording::Seen => &FORMS,
        Wording::ValHeld => &VAL_FORMS,
        Wording::OodHeld => &OOD_FORMS,
    }
}

/// Every form of `wording` that `pred` takes, with each of its nouns.
pub fn clauses_in_wording(wording: Wording, pred: Pred) -> Vec<String> {
    forms_of(wording)
        .iter()
        .filter(|f| f.preds.contains(&pred))
        .flat_map(|f| clauses_in(f, pred))
        .collect()
}

/// Every seen verbal form `pred` takes, with each of its nouns.
pub fn clauses(pred: Pred) -> Vec<String> {
    clauses_in_wording(Wording::Seen, pred)
}

fn val_clauses(pred: Pred) -> Vec<String> {
    clauses_in_wording(Wording::ValHeld, pred)
}

fn ood_clauses(pred: Pred) -> Vec<String> {
    clauses_in_wording(Wording::OodHeld, pred)
}

/// Every form `pred`'s seen verbal forms are written in, named and by pronoun.
pub fn forms(pred: Pred) -> Vec<String> {
    with_pronouns(pred, clauses(pred))
}

/// Every form `wording`'s verbal forms are written in for `pred`.
pub fn held_forms(wording: Wording, pred: Pred) -> Vec<String> {
    with_pronouns(pred, clauses_in_wording(wording, pred))
}

/// Whether `template` is a verbal form's, seen or held out.
pub fn is_verbal(template: &str) -> bool {
    static ALL: OnceLock<BTreeSet<String>> = OnceLock::new();
    let every = || {
        [Wording::Seen, Wording::ValHeld, Wording::OodHeld]
            .into_iter()
            .flat_map(|w| Pred::ALL.into_iter().flat_map(move |p| held_forms(w, p)))
            .collect()
    };
    ALL.get_or_init(every).contains(template)
}

/// The verbal forms' own draws, over the forms `wording` writes.
pub fn draws(world_seed: u64, weight: f64, wording: Wording) -> FrameDraws {
    let family = match wording {
        Wording::Seen => clauses,
        Wording::ValHeld => val_clauses,
        Wording::OodHeld => ood_clauses,
    };
    FrameDraws::of(world_seed, weight, STREAM, family).held(wording)
}
