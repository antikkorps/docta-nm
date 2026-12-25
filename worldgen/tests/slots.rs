//! A world must get all its questions: a slot left empty would shift the
//! "9 questions, 3 unanswerable" mix every score assumes, without a word.

use docta_worldgen::corpus::Options;
use docta_worldgen::mention_draws::Draws;
use docta_worldgen::model::{Entity, Fact, Kind, Obj, Pred, World};
use docta_worldgen::questions::generate;
use docta_worldgen::shared_frames::FrameDraws;
use docta_worldgen::sources::{Writing, withhold, write};
use docta_worldgen::split::Wording;
use rand::SeedableRng;
use rand::rngs::ChaCha8Rng;

/// One city and its three facts: far too few for nine distinct questions.
fn tiny_world() -> World {
    let fact = |id: &str, pred, n| Fact {
        id: id.into(),
        subj: "e1".into(),
        pred,
        obj: Obj::Int(n),
        negated: false,
    };
    World {
        world_id: "w_tiny".into(),
        seed: 1,
        entities: vec![Entity {
            id: "e1".into(),
            kind: Kind::City,
            name: "Brask".into(),
        }],
        facts: vec![
            fact("f1", Pred::FoundedIn, 1820),
            fact("f2", Pred::Population, 900),
            fact("f3", Pred::Elevation, 210),
        ],
    }
}

#[test]
#[should_panic(expected = "w_tiny: no question for slot")]
fn a_slot_no_draw_can_fill_stops_generation() {
    let world = tiny_world();
    let mut rng = ChaCha8Rng::seed_from_u64(0);
    let hidden = withhold(&world, &mut rng);
    let (mentions, frames) = (
        Draws::new(world.seed, 0.0),
        FrameDraws::new(world.seed, 0.0),
    );
    let writing = Writing {
        wording: Wording::Seen,
        mentions: &mentions,
        frames: &frames,
        common: &frames,
        openers: &docta_worldgen::openers::draws(1, 0.0),
        hedges: &docta_worldgen::hedges::draws(1, 0.0),
        joins: &docta_worldgen::joined::draws(1, 0.0),
        verbal: &docta_worldgen::verbal_forms::draws(1, 0.0, Wording::Seen),
        clauses: &docta_worldgen::more_clauses::draws(1, 0.0, Wording::Seen),
        dates: &docta_worldgen::dates::Draws::new(1, 0.0, Wording::Seen, &[]),
    };
    let sources = write(&world, &hidden, writing, &mut rng);
    let opts = Options {
        unanswerable_ratio: 0.33,
        max_hops: 2,
        trap_ratio: 0.0,
        mention_rate: 0.0,
        frame_weight: 0.0,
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
    generate(&world, &sources, &hidden, 3, &opts, Wording::Seen, &mut rng);
}
