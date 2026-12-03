//! Shared frames: generic sentences whose carrier noun is a slot, written for
//! several predicates of one kind, so a sentence's structure stops telling
//! its predicate (docs/design-sentence-structures.md).

mod common;

use common::{DEFAULT, corpora_in, corpora_n};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::model::{Kind, Pred};
use docta_worldgen::pronouns::Pronoun;
use docta_worldgen::shared_frames::{FRAMES, clauses, is_shared, key};
use docta_worldgen::split::Split;
use docta_worldgen::templates::{Written, by_pronoun};

const NO_FRAMES: Options = Options {
    frame_weight: 0.0,
    ..DEFAULT
};

/// Val's and ood's clauses (`clauses.rs`), their carrier noun and unit as N.
const HELD: [(Pred, &str); 18] = [
    (Pred::FoundedIn, "in {o}, {s} was founded."),
    (Pred::FoundedIn, "{s} has a N of {o}."),
    (Pred::Population, "the N of {s} is {o}."),
    (Pred::Population, "{s} has {o} N."),
    (Pred::BasedIn, "the N of {s} is {o}."),
    (Pred::BasedIn, "{s} sits in {o}."),
    (Pred::BornIn, "{o} is the year {s} was born."),
    (Pred::BornIn, "the N of {s} dates back to {o}."),
    (Pred::LivesIn, "the N of {s} is {o}."),
    (Pred::LivesIn, "{o} is the N of {s}."),
    (Pred::MemberOf, "{o} is the N of {s}."),
    (Pred::MemberOf, "{o} is N to {s}."),
    (Pred::Elevation, "the N of {s} is {o} N."),
    (Pred::Elevation, "{s} stands {o} N above sea level."),
    (Pred::Members, "{o} N belong to {s}."),
    (Pred::Members, "at the last census, {s} had {o} N."),
    (Pred::Height, "{s} stands at {o} N."),
    (Pred::Height, "at {o} N stands {s}."),
];

#[test]
fn a_frame_serves_no_predicate_of_a_kind_or_at_least_two() {
    // One predicate alone in a frame would own its structure again.
    for frame in FRAMES {
        for kind in [Kind::City, Kind::Guild, Kind::Person] {
            let n = kind
                .preds()
                .iter()
                .filter(|p| frame.preds.contains(p))
                .count();
            assert!(
                n == 0 || n >= 2,
                "{} serves {n} {kind:?} predicate",
                frame.template
            );
        }
    }
}

#[test]
fn no_frame_writes_a_predicate_in_its_val_or_ood_structure() {
    for (pred, held) in HELD {
        for clause in clauses(pred) {
            assert_ne!(key(pred, &clause), held, "{pred:?}: {clause}");
        }
    }
}

#[test]
fn about_a_quarter_of_seen_sentences_take_a_frame() {
    let (mut n, mut framed) = (0, 0);
    for c in corpora_n(200, &DEFAULT) {
        for p in c
            .sources
            .iter()
            .filter(|s| s.copy_of.is_none())
            .flat_map(|s| &s.phrasings)
        {
            n += 1;
            framed += usize::from(is_shared(&p.template));
        }
    }
    let share = framed as f64 / n as f64;
    assert!((0.20..=0.30).contains(&share), "framed share {share}");
}

#[test]
fn val_and_ood_never_take_a_frame_and_stay_as_they_were() {
    for split in [Split::Val, Split::Ood] {
        let (on, off) = (
            corpora_in(split, 100, &DEFAULT),
            corpora_in(split, 100, &NO_FRAMES),
        );
        for (a, b) in on.iter().zip(&off) {
            assert_eq!(
                format!("{a:?}"),
                format!("{b:?}"),
                "{split:?} {}",
                a.world.world_id
            );
        }
    }
}

/// Everything but the sentences' wording: questions whole, each source's
/// id, title, reliability, facts and false claims.
fn outside_wording(c: &Corpus) -> String {
    let sources: Vec<_> = c
        .sources
        .iter()
        .map(|s| {
            format!(
                "{} {} {} {:?} {:?}",
                s.id, s.title, s.reliability, s.facts, s.false_claims
            )
        })
        .collect();
    format!("{:?}\n{}", c.questions, sources.join("\n"))
}

#[test]
fn frames_change_only_the_wording_of_train_and_test() {
    for split in [Split::Train, Split::Test] {
        let (on, off) = (
            corpora_in(split, 100, &DEFAULT),
            corpora_in(split, 100, &NO_FRAMES),
        );
        for (a, b) in on.iter().zip(&off) {
            assert_eq!(
                outside_wording(a),
                outside_wording(b),
                "{split:?} {}",
                a.world.world_id
            );
        }
    }
}

#[test]
fn a_frame_takes_no_pronoun() {
    // "For it, the founding year is 1432." reads as nothing.
    for pred in Pred::ALL {
        for clause in clauses(pred) {
            let w = Written {
                text: String::new(),
                template: clause.clone(),
            };
            for p in Pronoun::ALL {
                assert_eq!(by_pronoun(&w, p, "1432"), None, "{clause}");
            }
        }
    }
}
