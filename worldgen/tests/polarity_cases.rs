//! The six cases a negated fact makes of a one-hop question are made on
//! purpose (docs/design-negation.md): left to chance, a world asks mostly
//! "the denial, beside its plain fact" and a plain question almost never
//! meets a denial.

mod common;

use common::denials::{CASES, case, stating};
use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::model::Kind;
use docta_worldgen::split::Split;
use std::collections::{BTreeMap, BTreeSet};

// The weight the cases are sized for: a subject denied twice, which four
// cases need, is rare below it.
const ON: Options = Options {
    negation_weight: 0.75,
    ..DEFAULT
};

fn counts(worlds: &[Corpus]) -> BTreeMap<&'static str, usize> {
    let mut seen = BTreeMap::new();
    for c in worlds {
        for q in &c.questions {
            if let Some(name) = case(c, q) {
                *seen.entry(name).or_insert(0) += 1;
            }
        }
    }
    seen
}

#[test]
fn every_case_is_met_often_and_none_far_more_than_another() {
    let seen = counts(&corpora_in(Split::Train, 300, &ON));
    let of = |name: &str| seen.get(name).copied().unwrap_or(0);
    let (least, most) = (
        CASES.iter().map(|c| of(c)).min().unwrap_or(0),
        CASES.iter().map(|c| of(c)).max().unwrap_or(0),
    );
    // `SHOW_CASES=1 cargo test --test polarity_cases -- --nocapture` prints
    // the counts: what the odds of crate::polarity_cases are set against.
    if std::env::var_os("SHOW_CASES").is_some() {
        eprintln!("{seen:?}");
    }
    assert!(least >= 45 && most <= 3 * least, "{seen:?}");
}

#[test]
fn a_plain_question_beside_a_denial_is_about_a_link_stated_or_not_as_it_has_an_answer() {
    let worlds = corpora_in(Split::Train, 300, &ON);
    let mut met = 0;
    for c in &worlds {
        for q in &c.questions {
            let plain = matches!(
                case(c, q),
                Some("plain_beside_denial" | "plain_asked_denial_only")
            );
            if !plain {
                continue;
            }
            let id = q
                .required_facts
                .first()
                .or(q.absent_fact.as_ref())
                .expect("one fact");
            let fact = c.world.fact(id).expect("a fact of the world");
            assert!(fact.pred.target().is_some() && !fact.negated, "{}", q.text);
            assert_eq!(q.answerable(), !stating(c, id).is_empty(), "{}", q.text);
            assert!(
                !q.text.contains(" not ") && !q.text.contains(" never "),
                "{}",
                q.text
            );
            let said = common::name(
                c,
                &match &fact.obj {
                    docta_worldgen::model::Obj::Entity(e) => e.clone(),
                    docta_worldgen::model::Obj::Int(_) => unreachable!("a link names an entity"),
                },
            );
            if q.answerable() {
                let source = stating(c, id)[0];
                assert_eq!(q.required_sources, vec![source.id.clone()]);
                assert_eq!(q.answer.as_deref(), Some(said.as_str()), "{}", q.text);
                assert!(source.text.contains(&said), "{}", source.text);
            } else {
                assert_eq!((&q.answer, q.absent_fact.as_ref()), (&None, Some(id)));
            }
            met += 1;
        }
    }
    assert!(met > 60, "{met}");
}

#[test]
fn no_fact_is_asked_by_two_one_hop_questions_of_a_world() {
    for c in &corpora_in(Split::Train, 300, &ON) {
        let mut asked = BTreeSet::new();
        let one_hop = |q: &&Question| q.hops == 1 && q.support.len() == 1;
        for q in c.questions.iter().filter(one_hop) {
            assert!(
                asked.insert(&q.support[0]),
                "{} twice: {}",
                q.support[0],
                q.text
            );
        }
    }
}

#[test]
fn a_world_asks_a_link_or_its_denial_not_both() {
    for c in &corpora_in(Split::Train, 300, &ON) {
        let mut pairs = BTreeSet::new();
        for q in c.questions.iter().filter(|q| case(c, q).is_some()) {
            let fact = c.world.fact(&q.support[0]).expect("a fact");
            assert!(pairs.insert((&fact.subj, fact.pred.as_str())), "{}", q.text);
        }
    }
}

#[test]
fn no_case_is_made_of_a_link_a_source_lies_about() {
    // A false claim is made about a link, never about its denial: the
    // link is found from the fact asked, whatever its polarity.
    let mut met = 0;
    for c in &corpora_in(Split::Train, 300, &ON) {
        let lied: BTreeSet<&String> = (c.sources.iter())
            .flat_map(|s| s.false_claims.iter().map(|(id, _)| id))
            .collect();
        for q in c.questions.iter().filter(|q| q.trap.is_none()) {
            if case(c, q).is_none() {
                continue;
            }
            let asked = c.world.fact(&q.support[0]).expect("a fact");
            let same = |f: &&docta_worldgen::model::Fact| {
                (&f.subj, f.pred) == (&asked.subj, asked.pred) && !f.negated
            };
            let link = c.world.facts.iter().find(same).expect("its link");
            assert!(!lied.contains(&link.id), "{}", q.text);
            met += 1;
        }
    }
    assert!(met > 300, "{met}");
}

/// (with an answer, all) of the questions `keep` picks among the one-hop
/// questions out of a trap that rest on one fact.
fn answered(worlds: &[Corpus], keep: impl Fn(&Corpus, &Question) -> bool) -> (f64, usize) {
    let (mut yes, mut all) = (0, 0);
    for c in worlds {
        let one_hop = |q: &&Question| q.shape == Primitive::Retrieve && q.trap.is_none();
        for q in c.questions.iter().filter(one_hop).filter(|q| keep(c, q)) {
            yes += usize::from(q.answerable());
            all += 1;
        }
    }
    (yes as f64 / all as f64, all)
}

#[test]
fn what_a_question_asks_says_nothing_of_having_an_answer() {
    // Neither its polarity nor whose link it asks: read from the question
    // alone, each would be a shortcut to abstention.
    let worlds = corpora_in(Split::Train, 1500, &ON);
    let asked = |c: &Corpus, q: &Question| c.world.fact(&q.support[0]).cloned();
    let denies = |c: &Corpus, q: &Question| asked(c, q).is_some_and(|f| f.negated);
    let link_of = |kind: Kind| {
        move |c: &Corpus, q: &Question| {
            let plain = asked(c, q).filter(|f| !f.negated && f.pred.target().is_some());
            plain.is_some_and(|f| c.world.entity(&f.subj).is_some_and(|e| e.kind == kind))
        }
    };
    let (denial, plain) = (
        answered(&worlds, denies),
        answered(&worlds, |c, q| !denies(c, q)),
    );
    let (person, guild) = (
        answered(&worlds, link_of(Kind::Person)),
        answered(&worlds, link_of(Kind::Guild)),
    );
    // A guild's link is asked far less often than a denial: on some 150
    // questions its share is read within 8 points at best, so this only
    // catches a gap like the 12 points it had before the kind was drawn
    // first. The calibration reads it on thousands
    // (experiments/negation-calibration).
    let close = |a: (f64, usize), b: (f64, usize), by: f64| {
        a.1.min(b.1) as f64 > 8.0 / by && (a.0 - b.0).abs() < by
    };
    assert!(
        close(denial, plain, 0.03),
        "denial {denial:?}, plain {plain:?}"
    );
    assert!(
        close(person, guild, 0.10),
        "person {person:?}, guild {guild:?}"
    );
    // Nor whether the plain fact is stated, for a question asking a denial:
    // a reader who finds "Orlan lives in Varnelle" must learn nothing of
    // whether "where does Orlan not live?" has an answer.
    let beside = |said: bool| {
        move |c: &Corpus, q: &Question| {
            let found = case(c, q);
            let stated = matches!(
                found,
                Some("denial_beside_plain" | "denial_asked_plain_only")
            );
            denies(c, q) && stated == said
        }
    };
    let (with, without) = (
        answered(&worlds, beside(true)),
        answered(&worlds, beside(false)),
    );
    assert!(
        close(with, without, 0.04),
        "plain stated {with:?}, not {without:?}"
    );
}
