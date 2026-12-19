//! A question known by three or six sentences is known by its sentences
//! (experiments/comparison-wordings, 2026-12-19). Here, what the step
//! writes: half of train's and test's questions said in a form, a lead, a
//! close or both, around the question as it was asked. "Weight 0 moves no
//! byte" is tests/determinism.rs's digests; whether val holds is measured
//! on val.

mod common;

use common::forms::{form_of, pairs};
use docta_worldgen::corpus::{Primitive, Question};
use docta_worldgen::question_forms::{CLOSES, LEADS, formed};
use docta_worldgen::split::Split;
use std::collections::BTreeSet;

/// A clause in a form, as (text, template).
fn say(clause: &str, lead: Option<&str>, close: Option<&str>) -> (String, String) {
    formed(
        &clause.replace("{s}", "Varnelle").replace("{o}", "Brask"),
        clause,
        lead,
        close,
    )
}

fn both(text: &str, template: &str) -> (String, String) {
    (text.to_string(), template.to_string())
}

#[test]
fn a_form_leads_closes_or_both_and_leaves_the_clause_its_words() {
    let clause = "How many inhabitants does {s} have?";
    assert_eq!(say(clause, None, None).1, clause);
    assert_eq!(
        say(clause, Some("I wonder: "), None),
        both(
            "I wonder: how many inhabitants does Varnelle have?",
            "I wonder: how many inhabitants does {s} have?"
        )
    );
    assert_eq!(
        say(clause, None, Some(", please?")).1,
        "How many inhabitants does {s} have, please?"
    );
    assert_eq!(
        say(clause, Some("My question: "), Some(", kindly?")),
        both(
            "My question: how many inhabitants does Varnelle have, kindly?",
            "My question: how many inhabitants does {s} have, kindly?"
        )
    );
}

/// A name keeps its capital after a lead: lowered, it would read as a word.
/// The template says whether the question opens on its subject.
#[test]
fn a_clause_opening_on_its_subject_keeps_the_capital() {
    assert_eq!(
        say("{s} or {o}: which lies higher?", Some("Question: "), None),
        both(
            "Question: Varnelle or Brask: which lies higher?",
            "Question: {s} or {o}: which lies higher?"
        )
    );
}

/// "I" is no first word to lower: "Question: i wonder whether" would give
/// the core a word no bare question has.
#[test]
fn a_clause_opening_on_i_keeps_it() {
    let clause = "I wonder whether {s} or {o} lies higher: which one?";
    assert_eq!(
        say(clause, Some("Question: "), None).0,
        "Question: I wonder whether Varnelle or Brask lies higher: which one?"
    );
}

/// Only the wording moves, in train and in test: each question that moved
/// is its clause in one form, text and template alike.
#[test]
fn a_form_is_said_around_the_question_as_it_was_asked() {
    for split in [Split::Train, Split::Test] {
        let (mut moved, mut total) = (0, 0);
        for (a, b) in pairs(split, 400) {
            assert_eq!(a.world, b.world);
            assert_eq!(
                a.sources, b.sources,
                "sources moved in {}",
                a.world.world_id
            );
            assert_eq!(a.questions.len(), b.questions.len());
            for (qa, qb) in a.questions.iter().zip(&b.questions) {
                let same_but_text = Question {
                    text: qb.text.clone(),
                    template: qb.template.clone(),
                    ..qa.clone()
                };
                assert_eq!(&same_but_text, qb, "more than the wording moved");
                total += 1;
                if qa.text != qb.text {
                    moved += 1;
                    assert!(form_of(qa, qb).is_some(), "{} became {}", qb.text, qa.text);
                    assert!(qa.text.ends_with('?'), "{}", qa.text);
                    // Read apart from `formed`: all but the first letter
                    // and the mark, as they were.
                    let kept = &qb.text[1..qb.text.len() - 1];
                    assert!(qa.text.contains(kept), "{}", qa.text);
                }
            }
        }
        let share = moved as f64 / total as f64;
        assert!(
            (0.46..0.54).contains(&share),
            "{share} of {total} in {split:?}"
        );
    }
}

/// Every shape takes forms, with or without an answer; every lead and every
/// close is said, alone and together.
#[test]
fn every_shape_takes_every_form() {
    let (mut leads, mut closes, mut both) = (BTreeSet::new(), BTreeSet::new(), 0);
    let mut shapes = BTreeSet::new();
    for (a, b) in pairs(Split::Train, 600) {
        for (qa, qb) in a.questions.iter().zip(&b.questions) {
            let Some((lead, close)) = form_of(qa, qb) else {
                continue;
            };
            shapes.insert((qa.shape.as_str(), qa.answer.is_some()));
            leads.extend(lead);
            closes.extend(close);
            both += usize::from(lead.is_some() && close.is_some());
        }
    }
    assert_eq!(leads.len(), LEADS.len(), "{leads:?}");
    assert_eq!(closes.len(), CLOSES.len(), "{closes:?}");
    assert!(both > 1000, "{both} questions led and closed");
    let all = [Primitive::Retrieve, Primitive::Chain, Primitive::Compare];
    for shape in all {
        for answerable in [true, false] {
            assert!(
                shapes.contains(&(shape.as_str(), answerable)),
                "{shape:?} {answerable}"
            );
        }
    }
}

/// Same seed, same options, same bytes, with the forms on as well.
#[test]
fn two_runs_say_the_same_forms() {
    let again = pairs(Split::Train, 100);
    for ((a, _), (b, _)) in pairs(Split::Train, 100).iter().zip(&again) {
        assert_eq!(a.questions, b.questions);
    }
}

#[test]
fn val_and_ood_do_not_move() {
    for split in [Split::Val, Split::Ood] {
        for (a, b) in pairs(split, 200) {
            assert_eq!(a.sources, b.sources);
            assert_eq!(a.questions, b.questions);
        }
    }
}
