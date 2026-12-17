//! Day and month questions (crate::date_parts): what the step writes, and
//! that it writes nothing else. "Weight 0 moves no byte" is
//! tests/determinism.rs's digests. Whether a core then tells a day from a
//! year is measured on val (experiments/day-questions).

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::date_parts::{Part, form, read};
use docta_worldgen::dates::{MONTHS, is_dated};
use docta_worldgen::model::Pred;
use docta_worldgen::split::Split;
use docta_worldgen::templates::question_phrasings;
use std::sync::OnceLock;

/// The loop of record's steps.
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
    ..DEFAULT
};

/// The same without the step.
const BEFORE: Options = Options {
    part_weight: 0.0,
    ..RECIPE
};

/// The step's questions, written out: a typo in the code must not pass by
/// being read back from the code.
const FORMS: [(Pred, Part, &str); 4] = [
    (
        Pred::BornIn,
        Part::Day,
        "On what day of the month was {s} born?",
    ),
    (Pred::BornIn, Part::Month, "In what month was {s} born?"),
    (
        Pred::FoundedIn,
        Part::Day,
        "On what day of the month was {s} founded?",
    ),
    (
        Pred::FoundedIn,
        Part::Month,
        "In what month was {s} founded?",
    ),
]; // fmt: skip

/// Train's first 1200 worlds with the step, built once: about one question
/// in seventeen worlds can ask a part, so the tests need that many.
fn train() -> &'static [Corpus] {
    static TRAIN: OnceLock<Vec<Corpus>> = OnceLock::new();
    TRAIN.get_or_init(|| corpora_in(Split::Train, 1200, &RECIPE))
}

fn part_of(q: &Question) -> Option<Part> {
    let found = FORMS.iter().find(|(_, _, f)| q.template == *f);
    found.map(|(_, part, _)| *part)
}

/// Every question with its corpus.
fn questions(corpora: &[Corpus]) -> impl Iterator<Item = (&Corpus, &Question)> {
    corpora
        .iter()
        .flat_map(|c| c.questions.iter().map(move |q| (c, q)))
}

/// The sources of `c` that state `fact`, truly or falsely.
fn stating<'a>(c: &'a Corpus, fact: &str) -> Vec<&'a docta_worldgen::corpus::Source> {
    let about = |s: &&docta_worldgen::corpus::Source| {
        s.phrasings.iter().any(|p| p.fact == fact) || s.false_claims.iter().any(|(f, _)| f == fact)
    };
    c.sources.iter().filter(about).collect()
}

/// Whether `q` could ask a part of a date, told from the data alone: a plain
/// retrieve question about a year one sentence writes in a date.
fn could(c: &Corpus, q: &Question) -> bool {
    if q.primitive != Primitive::Retrieve || !q.answerable() || q.trap.is_some() {
        return false;
    }
    let fact = common::fact(c, &q.support[0]);
    let year = matches!(fact.pred, Pred::BornIn | Pred::FoundedIn);
    let sources = stating(c, &fact.id);
    let dated = |p: &docta_worldgen::corpus::Phrasing| p.fact == fact.id && is_dated(&p.template);
    year && sources.len() == 1 && sources[0].phrasings.iter().any(dated)
}

#[test]
fn the_forms_are_the_ones_written_here() {
    for (pred, part, text) in FORMS {
        assert_eq!(form(pred, part), Some(text));
    }
    assert_eq!(form(Pred::Population, Part::Day), None);
}

/// A form is no other wording of its predicate's question, seen or held out.
#[test]
fn a_form_is_none_of_the_other_question_wordings() {
    for (pred, _, text) in FORMS {
        let q = question_phrasings(pred);
        for other in q.seen.iter().chain([&q.held_out, &q.val_held]) {
            assert_ne!(*other, text);
        }
    }
}

#[test]
fn a_date_is_read_back_from_its_words() {
    let t = "{s} was born on {m} {d}, {o}.";
    let text = "Kel Dorn was born on March 19, 1966. Ana Vel was born in 1970.";
    assert_eq!(read(t, text, "1966"), Some(("March", Some(19))));
    assert_eq!(
        read(
            "{s} was born in {m} {o}.",
            "Kel was born in May 1966.",
            "1966"
        ),
        Some(("May", None))
    );
    assert_eq!(
        read(
            "{s} was born on the {D} of {m} {o}.",
            "Kel was born on the 2nd of May 1966.",
            "1966"
        ),
        Some(("May", Some(2)))
    );
    assert_eq!(
        read(
            "{s} was born on {d} {m} {o}.",
            "Kel was born on 19 March 1966.",
            "1966"
        ),
        Some(("March", Some(19))),
        "19 March is not 9 March"
    );
} // fmt: skip

#[test]
fn a_date_written_twice_or_not_at_all_is_not_read() {
    let t = "{s} was born on {d} {m} {o}.";
    let twice = "Kel was born on 9 March 1966. Ana was born on 9 March 1966.";
    assert_eq!(read(t, twice, "1966"), None);
    let two = "Kel was born on 9 March 1966. Ana was born on 12 May 1966.";
    assert_eq!(read(t, two, "1966"), None);
    assert_eq!(read(t, "Kel was born in 1966.", "1966"), None);
    assert_eq!(
        read("{s} was born in {o}.", "Kel was born in 1966.", "1966"),
        None
    );
}

#[test]
fn half_of_the_questions_that_can_ask_a_part() {
    // Some 70 questions can: a fair coin then stays within 0.35 to 0.65 but
    // once in a hundred.
    let can: Vec<_> = questions(train()).filter(|(c, q)| could(c, q)).collect();
    let parts = can.iter().filter(|(_, q)| part_of(q).is_some()).count();
    let share = parts as f64 / can.len() as f64;
    assert!(can.len() > 50, "{} questions could", can.len());
    assert!((0.35..=0.65).contains(&share), "{share:.3}");
}

/// At weight 1 nearly every question that could, does: the rest is a date
/// that cannot be read back for sure (written twice in its source).
#[test]
fn at_weight_one_the_questions_that_can_ask_a_part() {
    let all = Options {
        part_weight: 1.0,
        ..RECIPE
    };
    let corpora = corpora_in(Split::Train, 600, &all);
    let can: Vec<_> = questions(&corpora).filter(|(c, q)| could(c, q)).collect();
    let parts = can.iter().filter(|(_, q)| part_of(q).is_some()).count();
    assert!(can.len() > 25, "{} questions could", can.len());
    assert!(
        parts as f64 >= 0.97 * can.len() as f64,
        "{parts} of {}",
        can.len()
    );
    let (mut days, mut months) = (0, 0);
    for (_, q) in questions(&corpora) {
        match part_of(q) {
            Some(Part::Day) => days += 1,
            Some(Part::Month) => months += 1,
            None => {}
        }
    }
    assert!(
        days > 5 && months > 5,
        "{days} day, {months} month questions"
    );
}

/// Test takes the step as train does.
#[test]
fn test_asks_parts_too() {
    let corpora = corpora_in(Split::Test, 600, &RECIPE);
    let parts = questions(&corpora)
        .filter(|(_, q)| part_of(q).is_some())
        .count();
    assert!(parts > 5, "{parts} part questions in test");
}

/// The answer is in the one source the question requires, inside a date
/// holding the fact's year; and nothing else in the world speaks of that
/// fact, so no other day or month can be read for it.
#[test]
fn a_part_is_answered_by_the_one_date_of_its_fact() {
    let mut seen = 0;
    for (c, q) in questions(train()) {
        let Some(part) = part_of(q) else { continue };
        seen += 1;
        assert!(could(c, q), "{} cannot ask a part", q.text);
        let fact = common::fact(c, &q.required_facts[0]);
        let (year, answer) = (
            common::render(c, &fact.obj),
            q.answer.as_deref().expect("answer"),
        );
        let source = c
            .sources
            .iter()
            .find(|s| s.id == q.required_sources[0])
            .expect("source");
        let dates: Vec<String> = match part {
            Part::Month => (1..=28)
                .flat_map(|d| {
                    [
                        format!("{answer} {d}, {year}"),
                        format!("{answer} {d}"),
                        format!(" {answer} {year}"),
                    ]
                })
                .filter(|d| {
                    d.ends_with(&year)
                        || source.text.contains(&format!("{d}st, {year}"))
                        || source.text.contains(&format!("{d}nd, {year}"))
                        || source.text.contains(&format!("{d}rd, {year}"))
                        || source.text.contains(&format!("{d}th, {year}"))
                })
                .collect(),
            Part::Day => MONTHS
                .iter()
                .flat_map(|m| {
                    [
                        format!("{m} {answer}, {year}"),
                        format!("{answer} {m} {year}"),
                        format!("{m} {answer}st, {year}"),
                        format!("{m} {answer}nd, {year}"),
                        format!("{m} {answer}rd, {year}"),
                        format!("{m} {answer}th, {year}"),
                        format!("the {answer}st of {m} {year}"),
                        format!("the {answer}nd of {m} {year}"),
                        format!("the {answer}rd of {m} {year}"),
                        format!("the {answer}th of {m} {year}"),
                    ]
                })
                .collect(),
        };
        assert!(
            dates.iter().any(|d| source.text.contains(d)),
            "{}: {answer} is not in a date of {year} in \"{}\"",
            q.text,
            source.text
        );
        match part {
            Part::Month => assert!(MONTHS.contains(&answer), "{answer}"),
            Part::Day => assert!(answer.parse::<u8>().is_ok_and(|d| (1..=28).contains(&d))),
        }
    }
    assert!(seen > 20, "{seen} part questions");
} // fmt: skip

/// A day is asked only where the date gives one.
#[test]
fn a_day_is_asked_only_of_a_date_with_a_day() {
    for (c, q) in questions(train()) {
        if part_of(q) != Some(Part::Day) {
            continue;
        }
        let fact = &q.required_facts[0];
        let p = c
            .sources
            .iter()
            .flat_map(|s| &s.phrasings)
            .find(|p| &p.fact == fact);
        let t = &p.expect("a sentence").template;
        assert!(
            t.contains("{d}") || t.contains("{D}"),
            "{} from {t}",
            q.text
        );
    }
} // fmt: skip

/// RECIPE above is a hand copy: the loop of record must really set the weight.
#[test]
fn the_loop_of_record_sets_the_weight() {
    let recipe = include_str!("../../recipes/loop.toml");
    assert!(
        recipe.contains(r#""--date-part-weight", "0.5""#),
        "recipes/loop.toml"
    );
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
            let same_but_asked = Question {
                text: qb.text.clone(),
                template: qb.template.clone(),
                answer: qb.answer.clone(),
                ..qa.clone()
            };
            assert_eq!(&same_but_asked, qb, "more than what is asked moved");
            if qa.text != qb.text || qa.answer != qb.answer {
                parts += 1;
                assert!(part_of(qa).is_some(), "{} became {}", qb.text, qa.text);
                assert_ne!(qa.answer, qb.answer, "{}", qa.text);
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
