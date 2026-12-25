//! Helpers shared by the corpus-level integration tests.

#![allow(dead_code)] // each test crate uses a different subset

pub mod denials;
pub mod fits;
pub mod forms;
pub mod held;
pub mod parts;
pub mod seal;

use docta_worldgen::corpus::excluded_names;
use docta_worldgen::corpus::{Corpus, Options, Source, build};
use docta_worldgen::model::{Fact, Obj};
use docta_worldgen::seed::world_seed;
use docta_worldgen::split::Split;
use docta_worldgen::world::generate_excluding;

/// The CLI defaults, traps included: the guards check what `just gen` writes.
pub const DEFAULT: Options = Options {
    unanswerable_ratio: 0.33,
    max_hops: 2,
    trap_ratio: 0.3,
    mention_rate: docta_worldgen::mentions::RATE,
    frame_weight: docta_worldgen::shared_frames::WEIGHT,
    common_weight: 0.0,
    opener_weight: 0.0,
    hedge_weight: 0.0,
    joined_weight: 0.0,
    verbal_weight: 0.0,
    clause_weight: 0.0,
    date_weight: 0.0,
    what_weight: 0.0,
    part_weight: 0.0,
    question_weight: 0.0,
    noun_weight: 0.0,
    comparison_weight: 0.0,
    form_weight: 0.0,
    negation_weight: 0.0,
};

/// Worlds without traps.
pub const PLAIN: Options = Options {
    trap_ratio: 0.0,
    ..DEFAULT
};

/// The 200 worlds most tests run on.
pub fn corpora(opts: &Options) -> Vec<Corpus> {
    corpora_n(200, opts)
}

pub fn fact<'a>(c: &'a Corpus, id: &str) -> &'a Fact {
    c.world
        .facts
        .iter()
        .find(|f| f.id == id)
        .expect("unknown fact")
}

pub fn name(c: &Corpus, id: &str) -> String {
    c.world.entity(id).expect("unknown entity").name.clone()
}

pub fn render(c: &Corpus, obj: &Obj) -> String {
    match obj {
        Obj::Int(n) => n.to_string(),
        Obj::Entity(id) => name(c, id),
    }
}

pub fn sources_with<'a>(c: &'a Corpus, fact_id: &str) -> Vec<&'a Source> {
    c.sources
        .iter()
        .filter(|s| s.facts.iter().any(|f| f == fact_id))
        .collect()
}

/// Worlds 0..n built with `opts`, as the train split writes them.
pub fn corpora_n(n: u64, opts: &Options) -> Vec<Corpus> {
    corpora_in(Split::Train, n, opts)
}

/// The global seed `just gen` uses: the guards check the worlds it ships.
pub const SEED: u64 = 42;

/// Worlds 0..n built with `opts` as `split` writes them, each from the seed
/// `just gen` derives for it (not the raw index).
pub fn corpora_in(split: Split, n: u64, opts: &Options) -> Vec<Corpus> {
    corpora_named(split, n, opts, opts)
}

/// The same with the names `names` leaves: two recipes compared on the very
/// same worlds, though one excludes names the other would draw.
#[allow(dead_code)]
pub fn corpora_named(split: Split, n: u64, opts: &Options, names: &Options) -> Vec<Corpus> {
    let extra = excluded_names(names);
    (0..n)
        .map(|i| {
            let world = generate_excluding(&format!("w_{i:06}"), world_seed(SEED, i), &extra);
            build(world, split, opts)
        })
        .collect()
}
