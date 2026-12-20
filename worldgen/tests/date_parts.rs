//! Day and month questions (crate::date_parts): the forms, how a date is
//! read back from a source, and how many questions take the step. What the
//! questions taken hold is tests/date_parts_corpus.rs; "weight 0 moves no
//! byte" is tests/determinism.rs's digests. Whether a core then tells a day
//! from a year is measured on val (experiments/day-questions).

mod common;

use common::corpora_in;
use common::parts::{FORMS, RECIPE, could, part_of, questions, train};
use docta_worldgen::corpus::Options;
use docta_worldgen::date_parts::{Part, form, read};
use docta_worldgen::model::Pred;
use docta_worldgen::split::Split;
use docta_worldgen::templates::question_phrasings;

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

/// RECIPE above is the recipe the step's arm trained on. The loop of record
/// holds only what a full tour has played: it takes the weight with the
/// tour that plays it, and this test turns with it.
#[test]
fn the_loop_of_record_waits_for_a_full_tour_to_set_the_weight() {
    let recipe = include_str!("../../recipes/loop.toml");
    assert!(!recipe.contains("--date-part-weight"), "recipes/loop.toml");
}
