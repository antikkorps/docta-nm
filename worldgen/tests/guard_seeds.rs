//! The guards check the worlds `just gen` ships: the same per-world seeds
//! (derived from the global seed 42), not the raw index, so a property that
//! holds only on the shipped sequence, or fails only there, is seen.

mod common;

use common::{DEFAULT, SEED, corpora_n};
use docta_worldgen::dataset::{Config, write};
use docta_worldgen::jsonl::lines;
use docta_worldgen::seed::world_seed;
use docta_worldgen::split::{Ratios, Split, assign};

#[test]
fn the_guards_build_the_worlds_just_gen_writes() {
    let ratios = Ratios::parse("0.7,0.1,0.1,0.1").expect("CLI default ratios");
    let dir = std::env::temp_dir().join(format!("docta-guard-seeds-{}", std::process::id()));
    let cfg = Config {
        seed: 42,
        worlds: 30,
        ratios,
        options: DEFAULT,
    };
    write(&cfg, &dir).expect("dataset written");
    let shipped = std::fs::read_to_string(dir.join("train.jsonl")).expect("train split");
    let built: String = corpora_n(30, &DEFAULT)
        .iter()
        .enumerate()
        .filter(|(i, _)| assign(world_seed(SEED, *i as u64), &ratios) == Split::Train)
        .flat_map(|(_, c)| lines(c, Split::Train))
        .map(|l| l + "\n")
        .collect();
    assert_eq!(
        built, shipped,
        "the guards' train worlds are not the shipped ones"
    );
}
