//! The questions asking a world's negated facts (docs/design-negation.md):
//! one-hop questions out of a trap, turned in place so the world keeps its
//! nine questions and its unanswerable ones.

mod common;

use common::{DEFAULT, corpora, corpora_in, name, render};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question, Source};
use docta_worldgen::model::Fact;
use docta_worldgen::negated_clauses::questions;
use docta_worldgen::split::Split;
use std::collections::BTreeSet;

const ON: Options = Options {
    negation_weight: 0.5,
    ..DEFAULT
};

fn denial<'a>(c: &'a Corpus, q: &Question) -> Option<&'a Fact> {
    let id = q.required_facts.first().or(q.absent_fact.as_ref())?;
    c.world.fact(id).filter(|f| f.negated)
}

fn stating<'a>(c: &'a Corpus, fact: &str) -> Vec<&'a Source> {
    let states = |s: &&Source| s.facts.iter().any(|f| f == fact);
    c.sources.iter().filter(states).collect()
}

/// Every question asking a negated fact, with its world and that fact.
fn asked(worlds: &[Corpus]) -> Vec<(&Corpus, &Question, &Fact)> {
    let mut out = Vec::new();
    for c in worlds {
        for q in &c.questions {
            out.extend(denial(c, q).map(|d| (c, q, d)));
        }
    }
    out
}

#[test]
fn a_negated_question_asks_in_a_form_of_its_split_about_its_subject() {
    for split in [Split::Train, Split::Val, Split::Ood] {
        let worlds = corpora_in(split, 100, &ON);
        let all = asked(&worlds);
        assert!(all.len() > 20, "{split:?}: {} asked", all.len());
        for (c, q, d) in all {
            let forms = questions(d.pred).expect("only a link is denied");
            let of_split = match split {
                Split::Val => q.template == forms.val_held,
                Split::Ood => q.template == forms.held_out,
                _ => forms.seen.contains(&q.template.as_str()),
            };
            assert!(of_split, "{split:?}: {}", q.template);
            assert!(q.text.contains(&name(c, &d.subj)), "{}", q.text);
            assert_eq!((q.shape, q.hops, q.trap), (Primitive::Retrieve, 1, None));
        }
    }
}

#[test]
fn an_answerable_one_is_answered_by_the_one_sentence_that_denies() {
    let worlds = corpora(&ON);
    let mut n = 0;
    for (c, q, d) in asked(&worlds).into_iter().filter(|a| a.1.answerable()) {
        n += 1;
        let sources = stating(c, &d.id);
        assert_eq!(sources.len(), 1);
        let ids: Vec<String> = sources.iter().map(|s| s.id.clone()).collect();
        assert_eq!(
            (&q.required_sources, &q.required_facts),
            (&ids, &vec![d.id.clone()])
        );
        let denied = render(c, &d.obj);
        assert_eq!(q.answer.as_ref(), Some(&denied));
        let whole = format!("{} {}", sources[0].title, sources[0].text);
        assert_eq!(whole.matches(&denied).count(), 1, "{whole}");
        assert_eq!(q.primitive, Primitive::Retrieve);
    }
    assert!(n > 50, "{n} answerable");
}

#[test]
fn an_unanswerable_one_asks_a_denial_no_source_states() {
    let worlds = corpora(&ON);
    let mut n = 0;
    for (c, q, d) in asked(&worlds).into_iter().filter(|a| !a.1.answerable()) {
        n += 1;
        assert!(stating(c, &d.id).is_empty(), "{d:?} is stated");
        assert_eq!(q.primitive, Primitive::SpotMissing);
        assert!(q.missing.is_some() && q.required_sources.is_empty());
        assert_eq!(q.expected_exit, None);
    }
    assert!(n > 20, "{n} unanswerable");
}

#[test]
fn a_world_keeps_its_questions_and_its_unanswerable_ones() {
    for (with, without) in corpora(&ON).iter().zip(corpora(&DEFAULT)) {
        assert_eq!(with.questions.len(), without.questions.len());
        for (new, old) in with.questions.iter().zip(&without.questions) {
            assert_eq!(new.id, old.id);
            assert_eq!((new.answerable(), new.shape), (old.answerable(), old.shape));
            if denial(with, new).is_some() {
                assert_eq!((old.shape, old.trap), (Primitive::Retrieve, None));
                assert!(old.answerable() || old.absent_fact.is_some());
            } else {
                assert_eq!((&new.text, &new.answer), (&old.text, &old.answer));
                assert_eq!(new.required_facts, old.required_facts);
            }
        }
    }
}

#[test]
fn no_denial_is_asked_twice_nor_under_a_trap() {
    for c in corpora(&ON) {
        let ids: Vec<&str> = c
            .questions
            .iter()
            .filter_map(|q| denial(&c, q))
            .map(|d| d.id.as_str())
            .collect();
        let once: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(once.len(), ids.len());
        for d in c.questions.iter().filter_map(|q| denial(&c, q)) {
            let claims = c.sources.iter().flat_map(|s| &s.false_claims);
            for (id, _) in claims {
                let f = common::fact(&c, id);
                assert!((&f.subj, f.pred) != (&d.subj, d.pred), "{d:?} under a trap");
            }
        }
    }
}

#[test]
fn asking_a_denial_says_nothing_of_having_an_answer() {
    // One-hop questions out of a trap go unanswered at a share of their
    // own; a negated one must go unanswered as often.
    let free = |q: &&Question| q.shape == Primitive::Retrieve && q.trap.is_none();
    let share = |qs: Vec<&Question>| {
        let missing = qs.iter().filter(|q| !q.answerable()).count();
        (missing as f64 / qs.len() as f64, qs.len())
    };
    let plain = corpora_in(Split::Train, 600, &DEFAULT);
    let all: Vec<&Question> = plain
        .iter()
        .flat_map(|c| &c.questions)
        .filter(free)
        .collect();
    let worlds = corpora_in(Split::Train, 600, &ON);
    let denying: Vec<&Question> = asked(&worlds).into_iter().map(|a| a.1).collect();
    let ((want, _), (got, n)) = (share(all), share(denying));
    assert!(
        n > 300 && (want - got).abs() < 0.05,
        "{got:.3} of {n}, {want:.3} wanted"
    );
}

#[test]
fn the_three_cases_of_polarity_are_all_met() {
    // Denied asked and denied stated; denied asked, only the plain fact
    // stated; plain asked, only the denial stated.
    let (mut both, mut plain_only, mut denied_only) = (0, 0, 0);
    for c in corpora(&ON) {
        let stated = |subj: &str, pred, negated| {
            let of = |f: &&Fact| f.subj == subj && f.pred == pred && f.negated == negated;
            c.world
                .facts
                .iter()
                .filter(of)
                .any(|f| !stating(&c, &f.id).is_empty())
        };
        for q in &c.questions {
            let id = q.required_facts.first().or(q.absent_fact.as_ref());
            let Some(f) = id.and_then(|id| c.world.fact(id)) else {
                continue;
            };
            if q.shape != Primitive::Retrieve || f.pred.target().is_none() {
                continue;
            }
            match (f.negated, q.answerable()) {
                (true, true) => both += 1,
                (true, false) => plain_only += usize::from(stated(&f.subj, f.pred, false)),
                (false, false) => denied_only += usize::from(stated(&f.subj, f.pred, true)),
                (false, true) => {}
            }
        }
    }
    // The third is rare as a question (4 in 200 worlds at this weight): a
    // plain question meets a denial far more often beside its answer, as a
    // sentence that is not enough. Its share is calibration's to set.
    let met = both > 30 && plain_only > 10 && denied_only > 0;
    assert!(met, "{both} {plain_only} {denied_only}");
}
