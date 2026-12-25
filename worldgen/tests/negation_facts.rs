//! The negated facts a world holds (docs/design-negation.md): for a share of
//! its links, another entity of the same kind the subject is not linked to.
//! Their sentences are in tests/negated_sentences.rs; nothing asks them yet.

mod common;

use common::{DEFAULT, corpora};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::jsonl::lines;
use docta_worldgen::model::{Fact, Obj};
use docta_worldgen::split::Split;

const ON: Options = Options {
    negation_weight: 0.5,
    ..DEFAULT
};

fn links(c: &Corpus) -> impl Iterator<Item = &Fact> {
    let plain = c.world.facts.iter().filter(|f| !f.negated);
    plain.filter(|f| f.pred.target().is_some())
}

fn denials(c: &Corpus) -> impl Iterator<Item = &Fact> {
    c.world.facts.iter().filter(|f| f.negated)
}

#[test]
fn the_default_holds_no_negated_fact() {
    assert_eq!(DEFAULT.negation_weight, 0.0);
    assert_eq!(corpora(&DEFAULT).iter().flat_map(denials).count(), 0);
}

#[test]
fn the_weight_sets_the_share_of_links_the_world_also_denies() {
    let worlds = corpora(&ON);
    let (links, denied) = (
        worlds.iter().flat_map(links).count(),
        worlds.iter().flat_map(denials).count(),
    );
    let share = denied as f64 / links as f64;
    assert!(
        (0.45..=0.55).contains(&share),
        "share {share} of {links} links"
    );
}

#[test]
fn a_denied_value_is_another_entity_of_the_same_kind_than_the_true_one() {
    for c in corpora(&ON) {
        for denial in denials(&c) {
            let of_same = |f: &&Fact| f.subj == denial.subj && f.pred == denial.pred;
            let truth: Vec<&Fact> = links(&c).filter(of_same).collect();
            assert_eq!(truth.len(), 1, "{denial:?}");
            assert_ne!(denial.obj, truth[0].obj, "the world denies what it holds");
            let Obj::Entity(id) = &denial.obj else {
                panic!("a number is denied: {denial:?}");
            };
            let kind = c
                .world
                .entity(id)
                .expect("a denied entity of the world")
                .kind;
            assert_eq!(Some(kind), denial.pred.target());
        }
    }
}

#[test]
fn a_link_is_denied_once_at_most_and_every_fact_keeps_its_own_id() {
    for c in corpora(&ON) {
        let mut seen: Vec<(&str, _)> = denials(&c).map(|f| (f.subj.as_str(), f.pred)).collect();
        let n = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), n);
        let mut ids: Vec<&str> = c.world.facts.iter().map(|f| f.id.as_str()).collect();
        let all = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all);
    }
}

#[test]
fn denying_moves_nothing_else() {
    // Questions and plain facts are those of the same worlds without
    // negation; what the sources gain is in tests/negated_sentences.rs.
    for (with, without) in corpora(&ON).iter().zip(corpora(&DEFAULT)) {
        assert_eq!(with.questions, without.questions);
        let plain: Vec<&Fact> = with.world.facts.iter().filter(|f| !f.negated).collect();
        assert_eq!(plain, without.world.facts.iter().collect::<Vec<_>>());
    }
}

#[test]
fn a_higher_weight_keeps_every_denial_of_a_lower_one_under_the_same_id() {
    // The id too: two arms at two weights can then be compared fact by fact.
    let more = Options {
        negation_weight: 0.8,
        ..DEFAULT
    };
    for (low, high) in corpora(&ON).iter().zip(corpora(&more)) {
        let kept: Vec<&Fact> = denials(&high).collect();
        for f in denials(low) {
            assert!(kept.contains(&f), "{f:?}");
        }
    }
}

#[test]
fn negated_facts_come_after_the_plain_ones_and_number_on_from_them() {
    // Readers that take the first fact of a subject and a relation count on
    // the plain one coming first.
    for c in corpora(&ON) {
        let facts = &c.world.facts;
        let plain = facts.iter().take_while(|f| !f.negated).count();
        assert!(facts[plain..].iter().all(|f| f.negated));
        let number = |f: &Fact| f.id[1..].parse::<usize>().expect("f<number>");
        let numbers: Vec<usize> = facts.iter().map(number).collect();
        assert!(facts.iter().all(|f| f.id.starts_with('f')));
        assert!(
            numbers.windows(2).all(|pair| pair[0] < pair[1]),
            "{numbers:?}"
        );
        assert!(numbers[plain..].iter().all(|&n| n > plain));
    }
}

#[test]
fn a_world_with_nothing_else_to_point_at_denies_nothing() {
    use docta_worldgen::model::{Entity, Kind, Pred, World};
    let entity = |id: &str, kind| Entity {
        id: id.into(),
        kind,
        name: id.to_uppercase(),
    };
    let lives = Fact {
        id: "f1".into(),
        subj: "e1".into(),
        pred: Pred::LivesIn,
        obj: Obj::Entity("e2".into()),
        negated: false,
    };
    let mut world = World {
        world_id: "w".into(),
        seed: 7,
        entities: vec![entity("e1", Kind::Person), entity("e2", Kind::City)],
        facts: vec![lives],
    };
    assert!(docta_worldgen::negations::facts(&world, 1.0).is_empty());
    world.entities.push(entity("e3", Kind::City));
    let denied = docta_worldgen::negations::facts(&world, 1.0);
    assert_eq!(denied.len(), 1);
    assert_eq!(
        (denied[0].obj.clone(), denied[0].negated),
        (Obj::Entity("e3".into()), true)
    );
}

#[test]
fn the_same_seed_denies_the_same() {
    assert_eq!(corpora(&ON), corpora(&ON));
}

#[test]
fn a_negated_fact_is_written_as_one_in_the_world_s_line() {
    let worlds = corpora(&ON);
    let c = worlds
        .iter()
        .find(|c| denials(c).count() > 0)
        .expect("a world that denies");
    let denial = denials(c).next().expect("its first negated fact");
    let Obj::Entity(other) = &denial.obj else {
        panic!("a number is denied: {denial:?}");
    };
    let written = format!(
        r#"{{"id":"{}","subj":"{}","pred":"{}","obj":"{}","negated":true}}"#,
        denial.id,
        denial.subj,
        denial.pred.as_str(),
        other
    );
    let world = &lines(c, Split::Train)[0];
    assert!(world.contains(&written), "{written} not in {world}");
    // No question asks it yet; a source may state it
    // (tests/negated_sentences.rs).
    let asked = |l: &&String| l.contains("\"type\":\"question\"");
    for line in lines(c, Split::Train).iter().filter(asked) {
        assert!(!line.contains(&format!("\"{}\"", denial.id)), "{line}");
    }
}
