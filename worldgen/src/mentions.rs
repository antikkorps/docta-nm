//! Mentions: a sentence may name a second entity of the world that it states
//! nothing about ("Varnelle, not to be confused with Brask, was founded in
//! 1432."). Without them a sentence near the asked name was always about it,
//! and a name next to a person always its city or its guild, so spotting a
//! name or a link word told which entity a sentence was about
//! (docs/design-hard-cases.md). The wordings speak of the text, never of the
//! world: no relation is asserted that ground truth does not hold.

use crate::corpus::Mention;
use crate::model::{Entity, Fact, Obj, World};
use crate::split::Wording;
use crate::templates::{Written, fill};
use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};

/// Wordings that put `{m}` before or after the name they stand next to.
pub struct Wordings {
    pub before: &'static [&'static str],
    pub after: &'static [&'static str],
}

// Each split has words of its own: a held-out wording must be new to a core
// trained on the seen ones, and none shares a word with frames or asides.
const SEEN: Wordings = Wordings {
    before: &[
        "the one the gazetteers, beside {m}, call ",
        "the one the indexes, next to {m}, name ",
        "the one the lists, along with {m}, give as ",
    ],
    after: &[
        ", not to be confused with {m}",
        ", often confused with {m}",
        ", a name often written next to {m}",
    ],
};
// val's and ood's "before" wordings are built otherwise than the seen ones
// ("the one the ..., ... {m}, call"): an unseen structure, not only unseen
// nouns, or "the name after the second comma" would carry over for free.
const VAL_HELD: Wordings = Wordings {
    before: &["whatever catalogues file after {m} as "],
    after: &[", easily mistaken for {m}"],
};
const OOD_HELD: Wordings = Wordings {
    before: &["what almanacs enter alongside {m} under the title "],
    after: &[", seldom told apart from {m}"],
};

pub fn wordings(wording: Wording) -> &'static Wordings {
    match wording {
        Wording::Seen => &SEEN,
        Wording::ValHeld => &VAL_HELD,
        Wording::OodHeld => &OOD_HELD,
    }
}

/// Default odds that a sentence names a second entity (`--mention-rate`).
/// Drawn for every sentence on the mentions' own stream, whatever its fact is
/// withheld or asked: mentions are as common next to an answerable
/// question's facts as next to any other.
pub const RATE: f64 = 1.0 / 3.0;

/// What a sentence states: a fact, with its true object or, for a false
/// claim, the wrong one it says instead.
pub struct Said<'a> {
    pub fact: &'a Fact,
    pub obj: &'a Obj,
}

/// `w` with another entity named next to its anchor: the bridge in a link
/// sentence, the subject otherwise. `names` are what `w`'s template was
/// filled with. The caller draws whether a sentence gets one, on the
/// mentions' own stream (crate::mention_draws).
pub fn add<R: Rng>(
    world: &World,
    said: Said,
    w: Written,
    names: (&str, &str),
    wording: Wording,
    rng: &mut R,
) -> (Written, Option<Mention>) {
    let (slot, anchor) = match said.obj {
        Obj::Entity(id) => ("{o}", id.as_str()),
        Obj::Int(_) => ("{s}", said.fact.subj.as_str()),
    };
    // A pronoun stands for the subject: nothing to name it next to.
    let (Some(at), Some(other)) = (w.template.find(slot), pick(world, &said, anchor, rng)) else {
        return (w, None);
    };
    let (text, before) = phrase(&w.template, at, &other.name, wordings(wording), rng);
    let at = if before { at } else { at + slot.len() };
    let filled = fill(
        &format!("{}{text}{}", &w.template[..at], &w.template[at..]),
        names.0,
        names.1,
    );
    let mention = Mention {
        entity: other.id.clone(),
        text,
        before,
    };
    (
        Written {
            text: filled,
            template: w.template,
        },
        Some(mention),
    )
}

/// An entity of the anchor's kind, never the sentence's own subject or
/// object, nor a false claim's true object: naming them would trap nothing,
/// or would set the true value beside the wrong one.
fn pick<'a, R: Rng>(
    world: &'a World,
    said: &Said,
    anchor: &str,
    rng: &mut R,
) -> Option<&'a Entity> {
    let kind = world.entity(anchor)?.kind;
    let own = |id: &str| {
        let obj = Obj::Entity(id.to_string());
        id == said.fact.subj || said.fact.obj == obj || *said.obj == obj
    };
    let others: Vec<&Entity> = world
        .entities
        .iter()
        .filter(|e| e.kind == kind && !own(&e.id))
        .collect();
    others.choose(rng).copied()
}

/// The words inserted before or after the slot at `at`, half and half, and
/// which. Before a possessive ("{s}'s") only "before" reads.
fn phrase<R: Rng>(
    template: &str,
    at: usize,
    name: &str,
    set: &Wordings,
    rng: &mut R,
) -> (String, bool) {
    let next = template[at + 3..].chars().next();
    let before = next == Some('\'') || rng.random_bool(0.5);
    let pool = if before { set.before } else { set.after };
    let mut text = pool
        .choose(rng)
        .expect("wordings are non-empty")
        .replace("{m}", name);
    if before && at == 0 {
        text = capitalised(&text);
    }
    // Mid-clause an aside closes with a comma; before "," or "." it needs none.
    if !before && next == Some(' ') {
        text.push(',');
    }
    (text, before)
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// `w`, whose subject a pronoun says, with a mention right after that
/// pronoun ("It, often confused with Brask, was founded in 1432."): the only
/// name in the sentence is then one it says nothing about. `at` is where the
/// subject stood before the pronoun took its place. A possessive or an
/// object pronoun ("Its population", "home to him") takes no aside: none.
pub fn after_pronoun<R: Rng>(
    world: &World,
    said: Said,
    (w, at): (Written, Option<usize>),
    names: (&str, &str),
    wording: Wording,
    rng: &mut R,
) -> (Written, Option<Mention>) {
    let end = at.and_then(|at| subject_pronoun_end(&w.template, at));
    let (Some(end), Some(other)) = (end, pick(world, &said, &said.fact.subj, rng)) else {
        return (w, None);
    };
    let next = w.template[end..].chars().next();
    let mut text = (wordings(wording).after)
        .choose(rng)
        .expect("wordings are non-empty")
        .replace("{m}", &other.name);
    if next == Some(' ') {
        text.push(',');
    }
    let template = format!("{}{text}{}", &w.template[..end], &w.template[end..]);
    let filled = fill(&template, names.0, names.1);
    let mention = Mention {
        entity: other.id.clone(),
        text,
        before: false,
    };
    (
        Written {
            text: filled,
            template: w.template,
        },
        Some(mention),
    )
}

/// Where the subject pronoun starting at `at` ends, if one does.
fn subject_pronoun_end(template: &str, at: usize) -> Option<usize> {
    let word = template.get(at..)?.split([' ', ',']).next()?;
    ["he", "she", "they", "it"]
        .contains(&word.to_lowercase().as_str())
        .then_some(at + word.len())
}
