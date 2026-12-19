//! A comparison asked in three sentences is known by its sentences: on val's
//! fourth wording a Read core read the first option named whichever was
//! asked, or another number about the asked one
//! (experiments/comparison-wordings, 2026-12-19). Here, what the step
//! writes: three more wordings per compared predicate, on half of train's
//! and test's comparisons, answerable or not. Whether val's own holds is
//! measured on val.

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::model::Pred;
use docta_worldgen::more_comparisons::forms;
use docta_worldgen::split::Split;
use docta_worldgen::templates::comparison_phrasings;

/// The loop of record's steps, and this one.
const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    verbal_weight: 0.25,
    date_weight: 0.5,
    what_weight: 0.5,
    part_weight: 0.5,
    question_weight: 0.5,
    comparison_weight: 0.5,
    ..DEFAULT
};

/// The same without the step.
const BEFORE: Options = Options {
    comparison_weight: 0.0,
    ..RECIPE
};

/// The step's wordings, written out: a typo in the code must not pass by
/// being read back from the code.
#[rustfmt::skip]
const FORMS: [(Pred, [&str; 3]); 6] = [
    (Pred::FoundedIn, [
        "Was {s} or {o} founded earlier?",
        "Is it {s} or {o} that was founded earlier?",
        "Compare {s} and {o}: which was founded earlier?",
    ]),
    (Pred::Population, [
        "Does {s} or {o} have the larger population?",
        "Is it {s} or {o} that has the larger population?",
        "Compare {s} and {o}: which has the larger population?",
    ]),
    (Pred::BornIn, [
        "Was {s} or {o} born earlier?",
        "Is it {s} or {o} that was born earlier?",
        "Compare {s} and {o}: who was born earlier?",
    ]),
    (Pred::Elevation, [
        "Does {s} or {o} lie higher?",
        "Is it {s} or {o} that lies higher?",
        "Compare {s} and {o}: which lies higher?",
    ]),
    (Pred::Members, [
        "Does {s} or {o} have more members?",
        "Is it {s} or {o} that has more members?",
        "Compare {s} and {o}: which has more members?",
    ]),
    (Pred::Height, [
        "Is {s} or {o} taller?",
        "Is it {s} or {o} that is taller?",
        "Compare {s} and {o}: who is taller?",
    ]),
];

fn added(q: &Question) -> Option<Pred> {
    FORMS
        .iter()
        .find(|(_, three)| three.contains(&q.template.as_str()))
        .map(|(pred, _)| *pred)
}

fn comparisons(corpora: &[Corpus]) -> Vec<(&Corpus, &Question)> {
    corpora
        .iter()
        .flat_map(|c| c.questions.iter().map(move |q| (c, q)))
        .filter(|(_, q)| q.shape == Primitive::Compare)
        .collect()
}

fn compared(c: &Corpus, q: &Question) -> Pred {
    common::fact(c, q.support.last().expect("a question rests on facts")).pred
}

#[test]
fn the_wordings_are_the_ones_written_here() {
    for pred in Pred::ALL {
        let written = FORMS.iter().find(|(p, _)| *p == pred).map(|(_, t)| t);
        assert_eq!(forms(pred), written, "{pred:?}");
        assert_eq!(written.is_some(), comparison_phrasings(pred).is_some());
    }
}

/// A wording is no other comparison, seen, val's or ood's, and does not
/// start as val's ("Of") or ood's ("Which of") do: val's stays a wording
/// train never read.
#[test]
fn a_wording_is_no_other_comparison_and_keeps_off_the_held_frames() {
    let all: Vec<&str> = FORMS.iter().flat_map(|(_, three)| *three).collect();
    for (i, text) in all.iter().enumerate() {
        assert!(!all[..i].contains(text), "{text} twice");
        assert!(!text.starts_with("Of ") && !text.starts_with("Which of "));
        assert_eq!(text.matches("{s}").count(), 1, "{text}");
        assert_eq!(text.matches("{o}").count(), 1, "{text}");
        assert!(text.find("{s}") < text.find("{o}") && text.ends_with('?'));
        for (pred, _) in FORMS {
            let c = comparison_phrasings(pred).expect("compared");
            assert!(!c.seen.contains(text) && *text != c.held_out && *text != c.val_held);
        }
    }
}

/// Half of the comparisons take a wording, with or without an answer, the
/// three about as often as each other, each for its own predicate.
#[test]
fn half_of_the_comparisons_take_a_wording_of_their_predicate() {
    let corpora = corpora_in(Split::Train, 1500, &RECIPE);
    let all = comparisons(&corpora);
    assert!(all.len() > 1500, "{} comparisons", all.len());
    for answerable in [true, false] {
        let mine: Vec<_> = all
            .iter()
            .filter(|(_, q)| q.answer.is_some() == answerable)
            .collect();
        let took = mine.iter().filter(|(_, q)| added(q).is_some()).count();
        let share = took as f64 / mine.len() as f64;
        assert!((0.44..0.56).contains(&share), "{share} of {}", mine.len());
    }
    let mut counts = std::collections::BTreeMap::new();
    for (c, q) in &all {
        if let Some(pred) = added(q) {
            assert_eq!(pred, compared(c, q), "{}", q.text);
            *counts.entry(q.template.clone()).or_insert(0usize) += 1;
        }
    }
    assert_eq!(counts.len(), 18, "{counts:?}");
    // Within a predicate: guilds are few, so their comparisons are too.
    for (_, three) in FORMS {
        let of = three.map(|text| counts[text]);
        let (low, high) = (of.iter().min().unwrap(), of.iter().max().unwrap());
        assert!(*low >= 15 && *high < low * 2, "{three:?}: {of:?}");
    }
}

#[test]
fn at_weight_one_every_seen_comparison_takes_a_wording() {
    let all = Options {
        comparison_weight: 1.0,
        ..RECIPE
    };
    for split in [Split::Train, Split::Test] {
        let corpora = corpora_in(split, 400, &all);
        let questions = comparisons(&corpora);
        assert!(questions.len() > 400, "{} comparisons", questions.len());
        for (_, q) in questions {
            assert!(added(q).is_some(), "{}", q.text);
        }
    }
}

/// Only the wording moves: the two names in the same order, the same
/// answer and facts, the same sources, and every other question as it was.
#[test]
fn a_wording_compares_the_same_two_in_the_same_order() {
    let (with, without) = (
        corpora_in(Split::Train, 600, &RECIPE),
        corpora_in(Split::Train, 600, &BEFORE),
    );
    let mut moved = 0;
    for (a, b) in with.iter().zip(&without) {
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
            if qa.text != qb.text {
                moved += 1;
                assert!(added(qa).is_some(), "{} became {}", qb.text, qa.text);
                assert_eq!(names(qa), names(qb), "{} became {}", qb.text, qa.text);
            }
        }
    }
    assert!(moved > 300, "{moved} comparisons took a wording");
}

/// The two names a comparison shows, in the order it shows them: what is
/// left of the text once the template's own words are taken out.
fn names(q: &Question) -> (String, String) {
    let (head, rest) = q.template.split_once("{s}").expect("a first name");
    let (mid, tail) = rest.split_once("{o}").expect("a second name");
    let inner = &q.text[head.len()..q.text.len() - tail.len()];
    let (s, o) = inner.split_once(mid).expect("the words between the names");
    (s.to_string(), o.to_string())
}

#[test]
fn val_and_ood_do_not_move() {
    for split in [Split::Val, Split::Ood] {
        let (with, without) = (
            corpora_in(split, 200, &RECIPE),
            corpora_in(split, 200, &BEFORE),
        );
        for (a, b) in with.iter().zip(&without) {
            assert_eq!(a.sources, b.sources);
            assert_eq!(a.questions, b.questions);
        }
    }
}
