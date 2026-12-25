//! The questions asking a world's negated facts (docs/design-negation.md):
//! one-hop questions out of a trap, turned in place so the world keeps its
//! nine questions and its unanswerable ones.

mod common;

use common::denials::{asked, denial, stating};
use common::{DEFAULT, corpora, corpora_in, name, render};
use docta_worldgen::corpus::{Options, Primitive};
use docta_worldgen::negated_clauses::questions;
use docta_worldgen::split::Split;
use std::collections::BTreeSet;

const ON: Options = Options {
    negation_weight: 0.5,
    ..DEFAULT
};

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
            // One whose words changed was turned into a case of polarity:
            // a denial asked, or a link beside its denial.
            if new.text != old.text {
                assert!(common::denials::case(with, new).is_some(), "{}", new.text);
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
