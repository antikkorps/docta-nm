//! Question-set quality: no redundancy, and no cue that gives away an
//! unanswerable question without reading the sources.

mod common;

use common::{DEFAULT, corpora, corpora_in, corpora_n};
use docta_worldgen::corpus::{Corpus, Primitive, Question};
use docta_worldgen::shared_frames::frame_of;
use docta_worldgen::split::Split;
use std::collections::BTreeSet;

#[test]
fn no_two_questions_ask_the_same_thing() {
    for c in corpora(&DEFAULT) {
        let keys: BTreeSet<_> = c
            .questions
            .iter()
            .filter(|q| q.answerable())
            .map(|q| {
                let facts: BTreeSet<_> = q.required_facts.iter().collect();
                (q.primitive.as_str(), facts)
            })
            .collect();
        let answerable = c.questions.iter().filter(|q| q.answerable()).count();
        assert_eq!(
            keys.len(),
            answerable,
            "redundant questions in {}",
            c.world.world_id
        );
    }
}

/// The fact a single-subject question is about: the one it reads, the one no
/// source states, or the one its sources disagree on.
fn subject_of<'a>(c: &'a Corpus, q: &Question) -> &'a str {
    let id = q.absent_fact.as_ref().unwrap_or(&q.support[0]);
    let f = c
        .world
        .facts
        .iter()
        .find(|f| &f.id == id)
        .expect("known fact");
    &c.world.entity(&f.subj).expect("known entity").name
}

/// Mean number of sources naming the subject of single-subject (`retrieve`
/// shaped) questions, answerable or not.
/// Mean number of sources naming the subject of the retrieve-shaped questions
/// that `keep` selects.
fn mean_mentions(corpora: &[Corpus], keep: impl Fn(&Question) -> bool) -> f64 {
    let counts: Vec<usize> = corpora
        .iter()
        .flat_map(|c| {
            c.questions
                .iter()
                .filter(|q| q.shape == Primitive::Retrieve && keep(q))
                .map(|q| {
                    let subject = subject_of(c, q);
                    c.sources
                        .iter()
                        .filter(|s| s.text.contains(subject))
                        .count()
                })
        })
        .collect();
    counts.iter().sum::<usize>() as f64 / counts.len() as f64
}

#[test]
fn unanswerable_subjects_are_as_documented_as_answerable_ones() {
    // A model sees one question with its sources. If the subject of an
    // unanswerable question were cited less, "few mentions => abstain" would
    // score without checking the predicate.
    // Questions without a trap: trapped subjects gain sources by design, a
    // known gap measured by the next test. 3,000 worlds: mentions add names
    // to sources, and on 1,000 the gap's sampling noise alone reached 0.15
    // (worlds 0-999: -0.154, 1000-1999: -0.014, 2000-2999: +0.019).
    let all = corpora_n(3000, &DEFAULT);
    let missing = mean_mentions(&all, |q| q.trap.is_none() && !q.answerable());
    let answerable = mean_mentions(&all, |q| q.trap.is_none() && q.answerable());
    assert!(
        (missing - answerable).abs() < 0.1,
        "unanswerable {missing:.3} vs answerable {answerable:.3}"
    );
}

#[test]
fn trapped_subjects_are_not_cited_more_than_today() {
    // Known shortcut (docs/design-challenge.md): a trap adds sources about its
    // subject, so "many mentions => trap" scores a little. Closing it needs
    // filler sources (v1.1); until then this fails if the gap grows. Measured
    // at 1.59 when v1 shipped (false consensus 7.1 sources against 3.3).
    let all = corpora_n(1000, &DEFAULT);
    let trapped = mean_mentions(&all, |q| q.trap.is_some());
    let plain = mean_mentions(&all, |q| q.trap.is_none());
    assert!(
        trapped / plain < 1.7,
        "trapped {trapped:.2} vs plain {plain:.2}"
    );
}

#[test]
fn every_question_shape_is_unanswerable_equally_often() {
    // If only some shapes could lack an answer, the question text alone would
    // predict abstention. Checked on ood too: its chain pool differs.
    for split in [Split::Train, Split::Ood] {
        let all = corpora_in(split, 1000, &DEFAULT);
        let questions: Vec<&Question> = all.iter().flat_map(|c| &c.questions).collect();
        let share = |qs: &[&&Question]| {
            qs.iter().filter(|q| !q.answerable()).count() as f64 / qs.len() as f64
        };
        let overall = share(&questions.iter().collect::<Vec<_>>());
        for shape in [Primitive::Retrieve, Primitive::Chain, Primitive::Compare] {
            let of_shape: Vec<_> = questions.iter().filter(|q| q.shape == shape).collect();
            let s = share(&of_shape);
            assert!(
                (s - overall).abs() < 0.03,
                "{split:?} {shape:?}: {s:.3} unanswerable vs {overall:.3}"
            );
        }
    }
}

/// Share of the questions, of one shape and answerability, whose asked
/// entity has a sentence written in a shared frame.
fn framed_share(corpora: &[Corpus], shape: Primitive, answerable: bool) -> f64 {
    let (mut n, mut framed) = (0, 0);
    for c in corpora {
        let fact = |id: &str| c.world.fact(id).expect("known fact");
        for q in c
            .questions
            .iter()
            .filter(|q| q.shape == shape && q.answerable() == answerable)
        {
            let asked: Vec<&str> = q
                .support
                .iter()
                .chain(&q.absent_fact)
                .map(|id| fact(id).subj.as_str())
                .collect();
            n += 1;
            framed += usize::from(
                c.sources
                    .iter()
                    .filter(|s| s.copy_of.is_none())
                    .flat_map(|s| &s.phrasings)
                    .any(|p| {
                        let f = fact(&p.fact);
                        asked.contains(&f.subj.as_str()) && frame_of(f.pred, &p.template).is_some()
                    }),
            );
        }
    }
    framed as f64 / n as f64
}

#[test]
fn a_framed_sentence_is_as_common_around_unanswerable_questions() {
    // What a reader of structures alone sees: a shared frame on the asked
    // entity. Were it rarer when the answer is missing, it would give
    // abstention away. (Another predicate's sentence in a frame, a
    // lookalike, IS commoner there, since each entity withholds one fact;
    // telling it apart takes reading its noun, which is the point.)
    // 3,000 worlds: over nine samples of 1,000, the gap's spread was 0.020
    // for retrieve, 0.015 for compare (which sat near -0.018), 0.014 for
    // chains: the bound stands at about four spreads.
    let all = corpora_n(3000, &DEFAULT);
    for shape in [Primitive::Retrieve, Primitive::Chain, Primitive::Compare] {
        let (no, yes) = (
            framed_share(&all, shape, false),
            framed_share(&all, shape, true),
        );
        assert!(
            (no - yes).abs() < 0.05,
            "{shape:?}: unanswerable {no:.3}, answerable {yes:.3}"
        );
    }
}
