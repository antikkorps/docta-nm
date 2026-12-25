//! The sentences stating a world's negated facts (docs/design-negation.md):
//! "Orlan Teste is not a member of Drousnol."
//!
//! Written after everything else, on a stream of their own: no sentence, no
//! source and no question written before moves. A sentence is added to a
//! source that names the denied value nowhere else, since every place an
//! answer stands in a required source is where Read must point; or it gets
//! a source of its own. A source stating a false claim hosts one at the
//! odds of any other, else a denial would mark the true side.
//!
//! Not every negated fact is written: an entity keeps one out of every
//! source, like its plain facts, so a question about a denial can go
//! unanswered. And none denies the value a false claim states for the same
//! subject and relation: it would decide a contradiction meant to be open.

use crate::corpus::{Phrasing, Source};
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

/// Writes the negated facts of `world` into `sources`, but those kept out.
pub fn write(world: &World, sources: &mut Vec<Source>, how: Writing) {
    let mut rng = ChaCha8Rng::seed_from_u64(world.seed);
    rng.set_stream(STREAM);
    let out = kept_out(world, &mut rng);
    for denial in world.facts.iter().filter(|f| f.negated) {
        // Drawn for every denial, written or not.
        let written = sentence(world, denial, how, &mut rng);
        let host = host(world, sources, denial, &mut rng);
        let own = alone(world, sources, denial, &written, &mut rng);
        if out.contains(&denial.id) || contested(world, sources, denial) {
            continue;
        }
        match (host, own) {
            (Some(at), _) => add(&mut sources[at], denial, written),
            (None, Some(source)) => sources.push(source),
            (None, None) => {}
        }
    }
}

/// One negated fact per entity that no source will state, when it has two;
/// its only one at even odds, else a relation an entity holds once (a
/// guild's seat) would never be denied in a source.
fn kept_out(world: &World, rng: &mut ChaCha8Rng) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for e in &world.entities {
        let subject = |f: &&Fact| f.negated && f.subj == e.id;
        let own: Vec<&Fact> = world.facts.iter().filter(subject).collect();
        let kept = match own.len() {
            0 => None,
            1 => rng.random_bool(LONE_OUT).then_some(own[0]),
            _ => own.choose(rng).copied(),
        };
        out.extend(kept.map(|f| f.id.clone()));
    }
    out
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

fn add(source: &mut Source, f: &Fact, written: Written) {
    source.text = format!("{} {}", source.text, written.text);
    source.phrasings.push(phrasing(f, written.template));
    source.facts.push(f.id.clone());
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
/// has: a copy cites its origin by a title that names it alone.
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
        id: format!("s{}", sources.len() + 1),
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
