//! The negated facts a world holds (docs/design-negation.md): for a share of
//! its links, another entity of the same kind the subject is not linked to.
//! Nothing writes or asks them yet: this is the world's ground truth only.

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
    // Sources, questions and plain facts are those of the same worlds
    // without negation: nothing writes or asks a negated fact yet.
    for (with, without) in corpora(&ON).iter().zip(corpora(&DEFAULT)) {
        assert_eq!(with.sources, without.sources);
        assert_eq!(with.questions, without.questions);
        let plain: Vec<&Fact> = with.world.facts.iter().filter(|f| !f.negated).collect();
        assert_eq!(plain, without.world.facts.iter().collect::<Vec<_>>());
    }
}

#[test]
fn a_higher_weight_keeps_every_denial_of_a_lower_one() {
    let more = Options {
        negation_weight: 0.8,
        ..DEFAULT
    };
    for (low, high) in corpora(&ON).iter().zip(corpora(&more)) {
        let kept: Vec<_> = denials(&high).map(|f| (&f.subj, f.pred, &f.obj)).collect();
        for f in denials(low) {
            assert!(kept.contains(&(&f.subj, f.pred, &f.obj)), "{f:?}");
        }
    }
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
    // Nothing else of the file knows it yet: no source states it, no question asks it.
    for line in &lines(c, Split::Train)[1..] {
        assert!(!line.contains(&format!("\"{}\"", denial.id)), "{line}");
    }
}
