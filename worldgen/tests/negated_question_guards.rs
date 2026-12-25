//! Guards on the questions asking a negated fact (docs/design-negation.md):
//! nothing but reading the polarity and the relation tells their answer.

mod common;

use common::denials::{asked, denial, stating};
use common::{DEFAULT, corpora, corpora_in, name};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::model::Fact;
use docta_worldgen::negated_clauses::questions;
use docta_worldgen::split::Split;
use std::collections::BTreeSet;

const ON: Options = Options {
    negation_weight: 0.75,
    ..DEFAULT
};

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

/// How many sentences of the world's sources name `subject`.
fn sentences_naming(c: &Corpus, subject: &str) -> usize {
    let who = name(c, subject);
    let texts = c.sources.iter().map(|s| s.text.as_str());
    texts.map(|t| t.matches(who.as_str()).count()).sum()
}

#[test]
fn its_subject_is_as_documented_with_an_answer_as_without() {
    // One denial of the subject is stated and one is not, whichever is
    // asked: else a subject no source denies anything of would say "no
    // answer" without the relation being read.
    let worlds = corpora_in(Split::Train, 600, &ON);
    let (mut with, mut without) = ((0, 0), (0, 0));
    for (c, q, d) in asked(&worlds) {
        let own = |f: &&Fact| f.negated && f.subj == d.subj;
        let stated = |f: &&&Fact| !stating(c, &f.id).is_empty();
        let all: Vec<&Fact> = c.world.facts.iter().filter(own).collect();
        assert_eq!((all.len(), all.iter().filter(stated).count()), (2, 1));
        let side = if q.answerable() {
            &mut with
        } else {
            &mut without
        };
        *side = (side.0 + sentences_naming(c, &d.subj), side.1 + 1);
    }
    let mean = |(sum, n): (usize, usize)| sum as f64 / n as f64;
    let (a, b) = (mean(with), mean(without));
    assert!(with.1 > 100 && without.1 > 50, "{with:?} {without:?}");
    assert!(
        (a - b).abs() < 0.1,
        "{a:.2} sentences with an answer, {b:.2} without"
    );
}

#[test]
fn a_negated_question_is_said_in_a_form_as_often_as_another() {
    let formed = Options {
        form_weight: 0.5,
        ..ON
    };
    let is_formed = |q: &&&Question| {
        let leads = docta_worldgen::question_forms::LEADS;
        leads.iter().any(|l| q.text.starts_with(l))
            || !q.template.ends_with("}?") && {
                docta_worldgen::question_forms::CLOSES
                    .iter()
                    .any(|c| q.text.ends_with(c))
            }
    };
    let worlds = corpora_in(Split::Train, 300, &formed);
    let denying: Vec<&Question> = asked(&worlds).into_iter().map(|a| a.1).collect();
    let plain = worlds.iter().flat_map(|c| &c.questions);
    let plain: Vec<&Question> = plain.filter(|q| !denying.contains(q)).collect();
    let share = |qs: &[&Question]| qs.iter().filter(is_formed).count() as f64 / qs.len() as f64;
    let (d, p) = (share(&denying), share(&plain));
    assert!(
        denying.len() > 100 && (d - p).abs() < 0.08,
        "{d:.2} denying, {p:.2} others"
    );
}

#[test]
fn every_seen_form_is_asked_and_no_relation_far_more_than_the_other() {
    let worlds = corpora_in(Split::Train, 600, &ON);
    let all = asked(&worlds);
    let used: BTreeSet<&str> = all.iter().map(|a| a.1.template.as_str()).collect();
    let mut by_pred = std::collections::BTreeMap::new();
    for (_, _, d) in &all {
        *by_pred.entry(d.pred).or_insert(0usize) += 1;
    }
    for (pred, n) in &by_pred {
        let forms = questions(*pred).expect("a link").seen;
        assert!(
            forms.len() >= 5 && forms.iter().all(|f| used.contains(f)),
            "{pred:?}"
        );
        let share = *n as f64 / all.len() as f64;
        assert!((0.35..=0.65).contains(&share), "{pred:?}: {share:.2}");
    }
    assert_eq!(by_pred.len(), 2, "a person's two links, and they only");
}

#[test]
fn a_higher_weight_turns_more_questions() {
    let count = |weight: f64| {
        let opts = Options {
            negation_weight: weight,
            ..DEFAULT
        };
        asked(&corpora(&opts)).len()
    };
    let (low, mid, high) = (count(0.3), count(0.6), count(1.0));
    assert!(
        0 < low && low * 2 < mid && mid * 3 < high * 2,
        "{low} {mid} {high}"
    );
}

#[test]
fn the_denial_asked_is_drawn_among_those_left() {
    // Not the first of the world each time: its first people would be the
    // ones a negated question is about.
    let mut later = 0;
    for c in corpora(&ON) {
        let is_stated = |f: &Fact| !stating(&c, &f.id).is_empty();
        let asked: Vec<&Fact> = c.questions.iter().filter_map(|q| denial(&c, q)).collect();
        for d in &asked {
            let other = |f: &&Fact| f.negated && f.subj != d.subj && !asked.contains(f);
            let paired = |f: &&Fact| {
                let own = |g: &&Fact| g.negated && g.subj == f.subj;
                let all: Vec<&Fact> = c.world.facts.iter().filter(own).collect();
                all.len() == 2 && is_stated(all[0]) != is_stated(all[1])
            };
            let same = |f: &&Fact| is_stated(f) == is_stated(d);
            let before = c.world.facts.iter().take_while(|f| f.id != d.id);
            later += usize::from(before.filter(other).filter(paired).any(|f| same(&f)));
        }
    }
    assert!(later > 20, "{later} asked past an earlier one left");
}
