//! What the day and month questions taken hold (crate::date_parts): the
//! answer is the one date of the fact, read once; a part goes unanswered as
//! often as a year; and nothing else moves.

mod common;

use common::corpora_in;
use common::parts::{BEFORE, RECIPE, could, part_of, questions, train, words};
use docta_worldgen::corpus::{Corpus, Question};
use docta_worldgen::date_parts::Part;
use docta_worldgen::dates::MONTHS;
use docta_worldgen::model::Pred;
use docta_worldgen::split::Split;

/// Train's answerable part questions, each with its part and its corpus.
fn answered() -> impl Iterator<Item = (&'static Corpus, &'static Question, Part)> {
    questions(train())
        .filter(|(_, q)| q.answerable())
        .filter_map(|(c, q)| part_of(q).map(|p| (c, q, p)))
}

/// The words of the one source `q` requires.
fn source_words(c: &Corpus, q: &Question) -> Vec<String> {
    let source = c.sources.iter().find(|s| s.id == q.required_sources[0]);
    words(&source.expect("source").text)
}

/// Whether the word at `at` stands in a date of `year`: a month and the
/// year within the four words around it ("the 2nd of May 1966" is "2",
/// "nd", "of", "May", "1966").
fn in_a_date(words: &[String], at: usize, year: &str) -> bool {
    let near = &words[at.saturating_sub(4)..(at + 5).min(words.len())];
    near.iter().any(|w| w == year) && near.iter().any(|w| MONTHS.contains(&w.as_str()))
}

/// The answer is in the one source the question requires, inside a date
/// holding the fact's year; nothing else in the world speaks of that fact.
#[test]
fn a_part_is_answered_by_the_one_date_of_its_fact() {
    let mut seen = 0;
    for (c, q, part) in answered() {
        seen += 1;
        assert!(could(c, q), "{} cannot ask a part", q.text);
        let year = common::render(c, &common::fact(c, &q.required_facts[0]).obj);
        let answer = q.answer.as_deref().expect("answer");
        let words = source_words(c, q);
        let at = words.iter().position(|w| w == answer);
        let at = at.unwrap_or_else(|| panic!("{}: no {answer} in its source", q.text));
        assert!(in_a_date(&words, at, &year), "{}: {answer}, {year}", q.text);
        match part {
            Part::Month => assert!(MONTHS.contains(&answer), "{answer}"),
            Part::Day => assert!(answer.parse::<u8>().is_ok_and(|d| (1..=28).contains(&d))),
        }
    }
    assert!(seen > 20, "{seen} part questions");
}

/// The reader counts every place the answer's words stand in the required
/// source as right: another sentence's 24th must not pass for this one's.
#[test]
fn the_answer_stands_once_in_its_source() {
    for (c, q, _) in answered() {
        let answer = q.answer.as_deref().expect("answer");
        let times = source_words(c, q).iter().filter(|w| *w == answer).count();
        assert_eq!(times, 1, "{}: {answer} stands {times} times", q.text);
    }
}

/// A day is asked only where the date gives one.
#[test]
fn a_day_is_asked_only_of_a_date_with_a_day() {
    for (c, q, _) in answered().filter(|(_, _, p)| *p == Part::Day) {
        let fact = &q.required_facts[0];
        let stated = c.sources.iter().flat_map(|s| &s.phrasings);
        let t = &stated
            .clone()
            .find(|p| &p.fact == fact)
            .expect("a sentence")
            .template;
        assert!(
            t.contains("{d}") || t.contains("{D}"),
            "{} from {t}",
            q.text
        );
    }
} // fmt: skip

/// Days and months are both asked, at the recipe's weight: a date with a
/// day (four forms of five) gives it half of the time, so about 0.4.
#[test]
fn a_day_is_asked_about_four_times_in_ten() {
    let (days, all) = answered().fold((0, 0), |(d, n), (_, _, p)| {
        (d + usize::from(p == Part::Day), n + 1)
    });
    let share = days as f64 / all as f64;
    assert!(
        (0.22..=0.58).contains(&share),
        "{days} of {all}: {share:.3}"
    );
}

/// Year questions with one hop, and how many of them have no answer.
fn unanswered_years(corpora: &[Corpus]) -> f64 {
    let year = |c: &Corpus, q: &Question| {
        let pred = common::fact(c, &q.support[0]).pred;
        q.hops == 1 && q.support.len() == 1 && matches!(pred, Pred::BornIn | Pred::FoundedIn)
    };
    let all: Vec<_> = questions(corpora).filter(|(c, q)| year(c, q)).collect();
    let years: Vec<_> = all.iter().filter(|(_, q)| part_of(q).is_none()).collect();
    years.iter().filter(|(_, q)| !q.answerable()).count() as f64 / years.len() as f64
}

/// No shortcut to an answer: a part question goes unanswered about as often
/// as a year question does, so its wording does not say "there is one".
#[test]
fn a_part_goes_unanswered_as_often_as_a_year() {
    let parts: Vec<_> = questions(train())
        .filter(|(_, q)| part_of(q).is_some())
        .collect();
    let none = parts.iter().filter(|(_, q)| !q.answerable()).count();
    let (share, years) = (none as f64 / parts.len() as f64, unanswered_years(train()));
    assert!(none > 10, "{none} unanswerable part questions");
    // Some 75 part questions: two standard deviations are 0.11.
    assert!(
        (share - years).abs() <= 0.12,
        "parts {share:.3}, years {years:.3}"
    );
    for (c, q) in parts.iter().filter(|(_, q)| !q.answerable()) {
        let absent = q.absent_fact.as_deref().expect("an absent fact");
        assert!(common::sources_with(c, absent).is_empty(), "{}", q.text);
        assert!(q.trap.is_none() && q.expected_exit.is_none(), "{}", q.text);
    }
} // fmt: skip

/// The same world and options write the same questions.
#[test]
fn the_step_is_deterministic() {
    let again = corpora_in(Split::Train, 100, &RECIPE);
    for (a, b) in train().iter().zip(&again) {
        assert_eq!(a.questions, b.questions, "{}", a.world.world_id);
    }
}

/// Only the wording and the answer of the questions taken move: no source,
/// no trap, no other question.
#[test]
fn only_the_questions_taken_move() {
    let without = corpora_in(Split::Train, 600, &BEFORE);
    let mut parts = 0;
    for (a, b) in train().iter().zip(&without) {
        assert_eq!(
            a.sources, b.sources,
            "sources moved in {}",
            a.world.world_id
        );
        assert_eq!(a.questions.len(), b.questions.len());
        for (qa, qb) in a.questions.iter().zip(&b.questions) {
            let (text, template, answer) =
                (qb.text.clone(), qb.template.clone(), qb.answer.clone());
            let same_but_asked = Question {
                text,
                template,
                answer,
                ..qa.clone()
            };
            assert_eq!(&same_but_asked, qb, "more than what is asked moved");
            if qa.text != qb.text || qa.answer != qb.answer {
                parts += 1;
                assert!(part_of(qa).is_some(), "{} became {}", qb.text, qa.text);
                assert!(qa.answer != qb.answer || !qa.answerable(), "{}", qa.text);
            }
        }
    }
    assert!(parts > 10, "{parts} questions took a form");
} // fmt: skip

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
