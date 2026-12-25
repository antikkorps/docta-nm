//! The sentences stating a world's negated facts (docs/design-negation.md):
//! "Orlan Teste is not a member of Drousnol."
//!
//! Written after everything else, on a stream of their own: no sentence
//! and no question written before changes. A sentence is added to a source
//! that names the denied value nowhere else, since every place an answer
//! stands in a required source is where Read must point; or it gets a
//! source of its own. A source stating a false claim hosts one at the odds
//! of any other, else a denial would mark the true side.
//!
//! Neither a place nor an id tells a denial: it opens or closes its source
//! at even odds (never in between, where it could part a pronoun from its
//! subject), and a source of its own goes to a random place, every source
//! renumbered after it as after the traps.
//!
//! Not every negated fact is written: an entity keeps one out of every
//! source, like its plain facts, so a question about a denial can go
//! unanswered. And none denies the value a false claim states for the same
//! subject and relation: it would decide a contradiction meant to be open.

use crate::corpus::{Phrasing, Question, Source};
use crate::model::{Fact, World};
use crate::negated_clauses::clauses;
use crate::sources::{Writing, name, render};
use crate::split::Wording;
use crate::templates::{self, Written};
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::collections::BTreeSet;

/// After the negated facts' own (crate::negations).
const STREAM: u64 = 12;

/// Odds that a negated sentence gets a source of its own.
const ALONE: f64 = 0.25;

/// Odds that an entity's only negated fact is kept out of every source.
const LONE_OUT: f64 = 0.5;
/// The share of one-hop questions out of a trap that have no answer, at
/// the recipe of `just gen` (worldgen/tests/polarity_cases.rs reads it).
const APART_OUT: f64 = 0.35;

/// Odds that a negated sentence opens its source; it closes it otherwise.
const FIRST: f64 = 0.5;

/// Writes the negated facts of `world` into `sources`, but those kept out.
/// `questions` follow the ids of their sources when these are renumbered.
pub fn write(world: &World, sources: &mut Vec<Source>, questions: &mut [Question], how: Writing) {
    if !world.facts.iter().any(|f| f.negated) {
        return;
    }
    let mut rng = ChaCha8Rng::seed_from_u64(world.seed);
    rng.set_stream(STREAM);
    let out = kept_out(world, sources, &mut rng);
    let mut added: Vec<Source> = Vec::new();
    for denial in world.facts.iter().filter(|f| f.negated) {
        // Drawn for every denial, written or not.
        let written = sentence(world, denial, how, &mut rng);
        let host = host(world, sources, denial, &mut rng);
        let first = rng.random_bool(FIRST);
        let own = alone(world, sources, denial, &written, &mut rng);
        if out.contains(&denial.id) || contested(world, sources, denial) {
            continue;
        }
        match (host, own) {
            (Some(at), _) => add(&mut sources[at], denial, written, first),
            (None, Some(source)) => added.push(source),
            (None, None) => {}
        }
    }
    crate::traps::insert_and_renumber(sources, added, questions, &mut rng);
}

/// One negated fact per entity that no source will state, when it has two;
/// its only one at even odds, else a relation an entity holds once (a
/// guild's seat) would never be denied in a source.
fn kept_out(world: &World, sources: &[Source], rng: &mut ChaCha8Rng) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for e in &world.entities {
        let subject = |f: &&Fact| f.negated && f.subj == e.id;
        let own: Vec<&Fact> = world.facts.iter().filter(subject).collect();
        let kept = match own.len() {
            0 => None,
            1 => rng.random_bool(LONE_OUT).then_some(own[0]),
            _ => one_of_two(world, sources, &own, rng),
        };
        out.extend(kept.map(|f| f.id.clone()));
    }
    out
}

/// Which of an entity's denials is kept out. When one of them denies a
/// link no source states, it is kept out at the odds of a question going
/// unanswered, not at even odds: a question without an answer asks the
/// denial kept out and one with an answer the stated one, so "the denial
/// stated, its link not" and "neither stated" are then open in worlds as
/// the questions that can make them are many. At even odds, whether the
/// plain fact is stated said something of the answer.
fn one_of_two<'a>(
    world: &World,
    sources: &[Source],
    own: &[&'a Fact],
    rng: &mut ChaCha8Rng,
) -> Option<&'a Fact> {
    let unstated = |d: &&&Fact| {
        let link = |f: &&Fact| !f.negated && f.subj == d.subj && f.pred == d.pred;
        let said = |f: &Fact| sources.iter().any(|s| s.facts.contains(&f.id));
        world.facts.iter().find(link).is_some_and(|f| !said(f))
    };
    let apart: Vec<&&Fact> = own.iter().filter(unstated).collect();
    match apart.as_slice() {
        [d] if rng.random_bool(APART_OUT) => Some(**d),
        [d] => own.iter().copied().find(|f| f.id != d.id),
        _ => own.choose(rng).copied(),
    }
}

/// The sentence denying `f`, in a clause of the split's wording, behind an
/// opener at the odds of any other sentence.
fn sentence(world: &World, f: &Fact, how: Writing, rng: &mut ChaCha8Rng) -> Written {
    let forms = clauses(f.pred).expect("only a link is denied");
    let seen = *forms.seen.choose(rng).expect("clauses are non-empty");
    let template = match how.wording {
        Wording::Seen => seen,
        Wording::ValHeld => forms.val_held,
        Wording::OodHeld => forms.held_out,
    };
    let (subj, obj) = (name(world, &f.subj), render(world, &f.obj));
    let w = Written {
        text: templates::fill(template, subj, &obj),
        template: template.to_string(),
    };
    match how.openers.pick(how.wording) {
        Some(o) => crate::openers::opened(o, w, None).0,
        None => w,
    }
}

/// The source `f`'s sentence joins, if it does not get its own: any but a
/// copy, which only repeats its origin, that names the denied value nowhere.
fn host(world: &World, sources: &[Source], f: &Fact, rng: &mut ChaCha8Rng) -> Option<usize> {
    let denied = render(world, &f.obj);
    let free =
        |s: &Source| s.copy_of.is_none() && !s.text.contains(&denied) && !s.title.contains(&denied);
    let hosts: Vec<usize> = (0..sources.len()).filter(|&i| free(&sources[i])).collect();
    let (shared, at) = (!rng.random_bool(ALONE), hosts.choose(rng).copied());
    at.filter(|_| shared)
}

/// `written` opening `source` or closing it, its phrasing and its fact at
/// the same end of theirs.
fn add(source: &mut Source, f: &Fact, written: Written, first: bool) {
    let at = |len: usize| if first { 0 } else { len };
    source.text = match first {
        true => format!("{} {}", written.text, source.text),
        false => format!("{} {}", source.text, written.text),
    };
    let p = phrasing(f, written.template);
    source.phrasings.insert(at(source.phrasings.len()), p);
    source.facts.insert(at(source.facts.len()), f.id.clone());
}

fn phrasing(f: &Fact, template: String) -> Phrasing {
    Phrasing {
        fact: f.id.clone(),
        template,
        mention: None,
        joined: None,
    }
}

/// A source for `f`'s sentence alone, under a title no source of the world
/// has: a copy cites its origin by a title that names it alone. An entity
/// has one written denial at most alone, so no two such sources share one.
fn alone(
    world: &World,
    sources: &[Source],
    f: &Fact,
    written: &Written,
    rng: &mut ChaCha8Rng,
) -> Option<Source> {
    let used: BTreeSet<&str> = sources.iter().map(|s| s.title.as_str()).collect();
    let titles = templates::titles(name(world, &f.subj));
    let free: Vec<&String> = titles
        .iter()
        .filter(|t| !used.contains(t.as_str()))
        .collect();
    let reliability = f64::from(rng.random_range(60..=100_u8)) / 100.0;
    Some(Source {
        // Until every source is renumbered; unlike any id of a written one.
        id: format!("n{}", f.id),
        title: (*free.choose(rng)?).clone(),
        reliability,
        text: written.text.clone(),
        phrasings: vec![phrasing(f, written.template.clone())],
        facts: vec![f.id.clone()],
        false_claims: Vec::new(),
        copy_of: None,
    })
}

/// Whether a source falsely states the denied value for `f`'s subject and
/// relation: the denial would settle that claim.
fn contested(world: &World, sources: &[Source], f: &Fact) -> bool {
    let same = |id: &String| {
        world
            .fact(id)
            .is_some_and(|t| t.subj == f.subj && t.pred == f.pred)
    };
    sources
        .iter()
        .flat_map(|s| &s.false_claims)
        .any(|(id, wrong)| wrong == &f.obj && same(id))
}
