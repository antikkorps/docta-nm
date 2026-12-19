//! A question known by three or six sentences is known by its sentences
//! (experiments/comparison-wordings, 2026-12-19). Here, what the step
//! writes: half of train's and test's questions said in a form, a lead, a
//! close or both, around the question as it was asked. "Weight 0 moves no
//! byte" is tests/determinism.rs's digests; whether val holds is measured
//! on val.

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::question_forms::{CLOSES, LEADS, formed};
use docta_worldgen::split::Split;
use std::collections::BTreeSet;

/// The loop of record's steps, the added wordings, and this one.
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
    form_weight: 0.5,
    ..DEFAULT
};

/// The same without the step.
const BEFORE: Options = Options {
    form_weight: 0.0,
    ..RECIPE
};

type Form = (Option<&'static str>, Option<&'static str>);

/// The (lead, close) `said` was said in, read back by saying the question
/// it was (`clause`) in every form: none, or exactly one.
fn form_of(said: &Question, clause: &Question) -> Option<Form> {
    let closes = || std::iter::once(None).chain(CLOSES.iter().copied().map(Some));
    let leads = std::iter::once(None).chain(LEADS.iter().copied().map(Some));
    let mut found = leads
        .flat_map(|l| closes().map(move |c| (l, c)))
        .filter(|(l, c)| l.is_some() || c.is_some())
        .filter(|(l, c)| {
            formed(&clause.text, &clause.template, *l, *c)
                == (said.text.clone(), said.template.clone())
        });
    let first = found.next();
    assert!(found.next().is_none(), "{}: two forms", said.text);
    first
}

fn pairs(split: Split, n: u64) -> Vec<(Corpus, Corpus)> {
    corpora_in(split, n, &RECIPE)
        .into_iter()
        .zip(corpora_in(split, n, &BEFORE))
        .collect()
}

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

/// "I wonder: ..., I wonder?" stutters: a lead and a close sharing a word
/// of their own are never said together.
#[test]
fn no_lead_is_said_with_a_close_that_echoes_it() {
    for (a, b) in pairs(Split::Train, 600) {
        for (qa, qb) in a.questions.iter().zip(&b.questions) {
            if let Some((Some(lead), Some(close))) = form_of(qa, qb) {
                let own = |s: &str| -> BTreeSet<String> {
                    s.split(|c: char| !c.is_ascii_alphabetic())
                        .filter(|w| w.len() > 3)
                        .map(str::to_ascii_lowercase)
                        .collect()
                };
                assert!(own(lead).is_disjoint(&own(close)), "{}", qa.text);
            }
        }
    }
}

/// The rules know a comparison by its two names around "or": a form leaves
/// them there.
#[test]
fn a_comparison_keeps_its_two_names_around_or() {
    for (a, _) in pairs(Split::Train, 300) {
        for q in a.questions.iter().filter(|q| q.shape == Primitive::Compare) {
            assert_eq!(
                q.template.matches("{s} or {o}").count(),
                1,
                "{}",
                q.template
            );
        }
    }
}

/// The search reads the question's own words and weighs the rare ones most:
/// a word the sources write too brings other excerpts ("Now, is it ... that
/// ..., would you say?" halved the comparisons that reached Read). No lead
/// and no close writes a word any source of a recipe's corpus writes.
#[test]
fn no_form_writes_a_word_the_sources_write() {
    let mut written = BTreeSet::new();
    for c in corpora_in(Split::Train, 400, &RECIPE) {
        for s in &c.sources {
            for w in format!("{} {}", s.title, s.text).split(|c: char| !c.is_ascii_alphabetic()) {
                written.insert(w.to_ascii_lowercase());
            }
        }
    }
    assert!(
        written.contains("is") && written.contains("and"),
        "the sources' words"
    );
    for form in LEADS.iter().chain(&CLOSES) {
        for word in form
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty())
        {
            assert!(
                !written.contains(&word.to_ascii_lowercase()),
                "{form:?}: {word:?}"
            );
        }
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
