//! The six cases a negated fact makes of a one-hop question are made on
//! purpose (docs/design-negation.md): left to chance, a world asks mostly
//! "the denial, beside its plain fact" and a plain question almost never
//! meets a denial.

mod common;

use common::denials::{CASES, case, stating};
use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Question};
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
            if q.answerable() {
                assert_eq!(q.required_sources, vec![stating(c, id)[0].id.clone()]);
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
