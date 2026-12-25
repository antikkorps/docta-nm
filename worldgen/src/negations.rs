//! The negated facts of a world (docs/design-negation.md): for a share of
//! its links, another entity of the same kind the subject is *not* linked
//! to. "Orlan lives in Varnelle" is a link; "Orlan does not live in Brask"
//! is its negated fact, true in the world like any other.
//!
//! Drawn after everything else, on a stream of their own, so a weight of 0
//! holds none and moves no byte, and a weight above 0 moves no source, no
//! question and no plain fact.

use crate::model::{Entity, Fact, Obj, World};
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};

/// The world itself is drawn on stream 0, its sources and questions on 1,
/// and the steps before this one took 2 to 10 (see crate::draws).
const STREAM: u64 = 11;

/// Adds to `world` the negated facts it holds at this weight, after its
/// plain facts: a reader that takes the first fact of a subject and a
/// relation still finds the plain one.
pub fn add(world: &mut World, weight: f64) {
    let denied = facts(world, weight);
    world.facts.extend(denied);
}

/// The negated facts `world` holds at this weight. Both draws are made for
/// every link whether its negated fact is kept or not, and a link is kept
/// when its draw falls under the weight; its id is its link's rank after
/// the plain facts. So a higher weight keeps every negated fact of a lower
/// one, under the same id: two arms can be compared fact by fact.
pub fn facts(world: &World, weight: f64) -> Vec<Fact> {
    let mut rng = ChaCha8Rng::seed_from_u64(world.seed);
    rng.set_stream(STREAM);
    let links = world.facts.iter().filter(|f| f.pred.target().is_some());
    let mut out: Vec<Fact> = Vec::new();
    for (rank, link) in links.enumerate() {
        let other = others(world, link).choose(&mut rng).map(|e| e.id.clone());
        let kept = rng.random::<f64>() < weight;
        if let Some(other) = other.filter(|_| kept) {
            out.push(Fact {
                id: format!("f{}", world.facts.len() + rank + 1),
                subj: link.subj.clone(),
                pred: link.pred,
                obj: Obj::Entity(other),
                negated: true,
            });
        }
    }
    out
}

/// The entities of the kind `link` points to, except the one it points to:
/// what the subject is not linked to. Never empty in a generated world
/// (three cities and two guilds at least), but a world with one entity of a
/// kind simply denies nothing for it.
fn others<'a>(world: &'a World, link: &Fact) -> Vec<&'a Entity> {
    let kind = link.pred.target();
    let truth = |e: &&Entity| Obj::Entity(e.id.clone()) != link.obj;
    let of_kind = world.entities.iter().filter(|e| Some(e.kind) == kind);
    of_kind.filter(truth).collect()
}
