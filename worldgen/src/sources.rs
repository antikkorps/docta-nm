//! Source documents: the world's facts, minus the withheld ones, spread over
//! short template-written texts.

use crate::corpus::{Mention, Source};
use crate::mention_draws::Draws;
use crate::mentions;
use crate::model::{Fact, Obj, Pred, World};
use crate::pronouns::Pronoun;
use crate::shared_frames::FrameDraws;
use crate::split::Wording;
use crate::templates;
use rand::seq::{IndexedRandom, SliceRandom};
use rand::{Rng, RngExt};
use std::collections::BTreeSet;

/// Picks one fact per entity that no source will state. Every entity is thus
/// equally under-documented, so how often a subject is cited never tells
/// whether a question about it is answerable.
pub fn withhold<R: Rng>(world: &World, rng: &mut R) -> BTreeSet<String> {
    world
        .entities
        .iter()
        .map(|e| {
            let own: Vec<&Fact> = world.facts.iter().filter(|f| f.subj == e.id).collect();
            own.choose(rng).expect("every entity has facts").id.clone()
        })
        .collect()
}

/// Odds that the next fact of a source is about the subject just named, when
/// one is left: a pronoun needs its subject named just before.
const SAME_SUBJECT: f64 = 0.3;
/// Odds that a later sentence about a subject already named says its pronoun:
/// high, since grouping by subject is kept low (more of it would cite each
/// subject in fewer sources and widen the "many mentions => trap" gap).
const BY_PRONOUN: f64 = 0.7;

/// How a world's sentences are written: its split's wording, and the
/// mentions', frames', common forms', verbal forms' and added clauses' own
/// draws.
#[derive(Clone, Copy)]
pub struct Writing<'a> {
    pub wording: Wording,
    pub mentions: &'a Draws,
    pub frames: &'a FrameDraws,
    pub common: &'a FrameDraws,
    pub openers: &'a crate::draws::WeightedDraws,
    pub hedges: &'a crate::draws::WeightedDraws,
    pub joins: &'a crate::draws::WeightedDraws,
    pub verbal: &'a FrameDraws,
    pub clauses: &'a FrameDraws,
    pub dates: &'a crate::dates::Draws,
}

/// Spreads every non-withheld fact over sources of 1 to 3 facts each. Shuffling
/// first means a 2-hop question often needs two different sources.
pub fn write<R: Rng>(
    world: &World,
    withheld: &BTreeSet<String>,
    how: Writing,
    rng: &mut R,
) -> Vec<Source> {
    let mut visible: Vec<&Fact> = world
        .facts
        .iter()
        .filter(|f| !withheld.contains(&f.id))
        .collect();
    visible.shuffle(rng);
    let mut sources = Vec::new();
    while !visible.is_empty() {
        let size = rng.random_range(1..=3).min(visible.len());
        let group = take_group(&mut visible, size, rng);
        sources.push(source(world, sources.len() + 1, &group, how, rng));
    }
    sources
}

/// The next `size` facts, each one at `SAME_SUBJECT` odds about the subject of
/// the fact before it when such a fact is left: a pronoun needs that order.
fn take_group<'a, R: Rng>(rest: &mut Vec<&'a Fact>, size: usize, rng: &mut R) -> Vec<&'a Fact> {
    let mut group = vec![rest.remove(0)];
    while group.len() < size {
        let last = &group[group.len() - 1].subj;
        let same = rest.iter().position(|f| &f.subj == last);
        let at = match same {
            Some(i) if rng.random_bool(SAME_SUBJECT) => i,
            _ => 0,
        };
        group.push(rest.remove(at));
    }
    group
}

fn source<R: Rng>(world: &World, n: usize, facts: &[&Fact], how: Writing, rng: &mut R) -> Source {
    // Hedges, then openers, come last: a true source's sentences here,
    // false-claim origins in crate::liars; a copy repeats its origin.
    let written: Vec<_> = sentences(world, facts, how, rng)
        .into_iter()
        .zip(facts)
        .map(|((w, m), f)| (hedge(world, f, w, how), m, f))
        .map(|(w, m, f)| (dated(&w, f.pred, &f.obj, world, how).unwrap_or(w), m))
        .map(|(w, m)| match how.openers.pick(how.wording) {
            Some(o) => crate::openers::opened(o, w, m),
            None => (w, m),
        })
        .collect();
    // Joins come after hedges and openers: each clause is written whole first.
    let units = facts
        .iter()
        .zip(written)
        .map(|(f, (written, mention))| crate::joined::Unit {
            named: named(world, &f.subj, &mention),
            fact: f.id.clone(),
            subject: f.subj.clone(),
            written,
            mention,
        })
        .collect();
    let (text, phrasings) = crate::joined::join(units, how.joins, how.wording);
    Source {
        id: format!("s{n}"),
        title: templates::title(name(world, &facts[0].subj), rng),
        // Hundredths keep the JSON value short and exact ("0.85").
        reliability: f64::from(rng.random_range(60..=100_u8)) / 100.0,
        text: text.join(" "),
        phrasings,
        facts: facts.iter().map(|f| f.id.clone()).collect(),
        false_claims: Vec::new(),
        copy_of: None,
    }
}

/// `w` hedged before its value when `f` gives a number and the draw says so.
pub fn hedge(world: &World, f: &Fact, w: templates::Written, how: Writing) -> templates::Written {
    hedged(&w, &f.obj, world, how).unwrap_or(w)
}

/// The hedged sentence, if `obj` is a number, a hedge is drawn and it fits.
pub fn hedged(
    w: &templates::Written,
    obj: &Obj,
    world: &World,
    how: Writing,
) -> Option<templates::Written> {
    // Only a number is drawn for, so the share is among sentences giving one.
    matches!(obj, Obj::Int(_)).then_some(())?;
    let h = how.hedges.pick(how.wording)?;
    crate::hedges::hedged(h, w, &render(world, obj))
}

/// The sentence with its year in a date, if `pred` gives a year, a date is
/// drawn and it fits (crate::dates). Drawn for every year sentence, fitting
/// or not, hedged or not: the share is among those, on both sides of a
/// contradiction alike.
pub fn dated(
    w: &templates::Written,
    pred: Pred,
    obj: &Obj,
    world: &World,
    how: Writing,
) -> Option<templates::Written> {
    matches!(pred, Pred::FoundedIn | Pred::BornIn).then_some(())?;
    crate::dates::dated(how.dates.pick()?, w, &render(world, obj))
}

/// One sentence per fact, each perhaps naming a second entity (a mention).
fn sentences<R: Rng>(
    world: &World,
    facts: &[&Fact],
    how: Writing,
    rng: &mut R,
) -> Vec<(templates::Written, Option<Mention>)> {
    let mut out: Vec<(templates::Written, Option<Mention>)> = Vec::new();
    for (i, f) in facts.iter().enumerate() {
        // Only right after a sentence about the same subject, and never after
        // one naming someone the same pronoun could stand for: with such a
        // name in between, even a person could not tell whom it means.
        let same = i > 0 && facts[i - 1].subj == f.subj;
        let blocked = same && ambiguous(world, f, &out[i - 1].1);
        out.push(sentence(world, f, (same, blocked), how, rng));
    }
    out
}

/// One fact's sentence, by pronoun when its subject is the last one's, no
/// mention blocks it (`blocked`) and the odds say so, perhaps with a mention.
fn sentence<R: Rng>(
    world: &World,
    f: &Fact,
    (same, blocked): (bool, bool),
    how: Writing,
    rng: &mut R,
) -> (templates::Written, Option<Mention>) {
    let (wording, mentions) = (how.wording, how.mentions);
    let (subj, obj) = (name(world, &f.subj), render(world, &f.obj));
    let own = templates::sentence(f.pred, subj, &obj, wording, rng);
    let (shared, family) = shared(f.pred, how);
    // Drawn for every sentence, whatever its fact is withheld or asked, and
    // whether its subject is named or said by pronoun: otherwise how many
    // facts read by pronoun, which the withheld fact shifts, would set how
    // many mentions a subject gets.
    let mention = mentions.happens();
    // Drawn whenever the subject is the last one's, as before mentions:
    // a mention that blocks the pronoun moves no draw of the world.
    let drawn = same && rng.random_bool(BY_PRONOUN) && !blocked;
    let named = framed_or_own(world, f, (own, shared), drawn, family);
    let at = named.template.find("{s}");
    let w = match drawn {
        true => pronoun_of(world, f, &named).unwrap_or(named),
        false => named,
    };
    let said = mentions::Said {
        fact: f,
        obj: &f.obj,
    };
    let by_pronoun = !w.template.contains("{s}") && matches!(f.obj, Obj::Int(_));
    match (mention, by_pronoun) {
        (false, _) => (w, None),
        (true, true) => mentions.after_pronoun(world, said, (w, at), (subj, &obj), wording),
        (true, false) => mentions.add(world, said, w, (subj, &obj), wording),
    }
}

/// The shared clause drawn for a sentence stating `pred`, if any, and the
/// family it is of: a frame, else a common form, else a verbal form, else
/// an added clause. Each family draws for every sentence, taken or not, so
/// no family's weight moves another's share or draws.
pub(crate) fn shared<'a>(pred: Pred, how: Writing<'a>) -> (Option<String>, &'a FrameDraws) {
    let framed = how.frames.pick(pred, how.wording);
    let common = how.common.pick(pred, how.wording);
    let verbal = how.verbal.pick(pred, how.wording);
    let added = how.clauses.pick(pred, how.wording);
    match (framed, common, verbal) {
        (Some(t), _, _) => (Some(t), how.frames),
        (None, Some(t), _) => (Some(t), how.common),
        (None, None, Some(t)) => (Some(t), how.verbal),
        (None, None, None) => (added, how.clauses),
    }
}

/// Whether the name a sentence mentions takes the pronoun `f`'s subject would.
/// Each entity a sentence names, with its pronoun: the subject, then the
/// mention if any (crate::joined keeps a later pronoun unambiguous).
fn named(world: &World, subject: &str, mention: &Option<Mention>) -> Vec<(String, Pronoun)> {
    let ids = std::iter::once(subject).chain(mention.iter().map(|m| m.entity.as_str()));
    ids.filter_map(|id| {
        world
            .entity(id)
            .map(|e| (id.to_string(), Pronoun::of(world.seed, e)))
    })
    .collect()
}

fn ambiguous(world: &World, f: &Fact, mention: &Option<Mention>) -> bool {
    let pronoun = |id: &str| world.entity(id).map(|e| Pronoun::of(world.seed, e));
    mention
        .as_ref()
        .is_some_and(|m| pronoun(&m.entity) == pronoun(&f.subj))
}

/// The shared clause drawn (of whichever family `shared` gave), else the
/// sentence's own. The pronoun decides, the shared clause gives way: one a
/// pronoun cannot say ("For it, ...") is drawn again among its family's that
/// can, else the own clause stands, so neither family lowers how many
/// subjects are said by pronoun.
fn framed_or_own(
    world: &World,
    f: &Fact,
    (own, framed): (templates::Written, Option<String>),
    by_pronoun: bool,
    frames: &FrameDraws,
) -> templates::Written {
    let (subj, obj) = (name(world, &f.subj), render(world, &f.obj));
    let named = |t: String| templates::Written {
        text: templates::fill(&t, subj, &obj),
        template: t,
    };
    let Some(t) = framed else { return own };
    if !by_pronoun || templates::by_pronoun(&named(t.clone()), pronoun(world, f), &obj).is_some() {
        return named(t);
    }
    frames
        .pick_with(f.pred, pronoun(world, f))
        .map_or(own, named)
}

fn pronoun(world: &World, fact: &Fact) -> Pronoun {
    let subject = world
        .entity(&fact.subj)
        .expect("facts reference existing entities");
    Pronoun::of(world.seed, subject)
}

/// `named` with its subject said by pronoun, where one reads naturally.
fn pronoun_of(
    world: &World,
    fact: &Fact,
    named: &templates::Written,
) -> Option<templates::Written> {
    templates::by_pronoun(named, pronoun(world, fact), &render(world, &fact.obj))
}

/// Name of an entity of the world.
pub fn name<'a>(world: &'a World, id: &str) -> &'a str {
    &world
        .entity(id)
        .expect("facts reference existing entities")
        .name
}

/// How an object reads in text and in answers.
pub fn render(world: &World, obj: &Obj) -> String {
    match obj {
        Obj::Int(n) => n.to_string(),
        Obj::Entity(id) => name(world, id).to_string(),
    }
}
