//! Full dates (vocabulary step 6): what the forms are, apart from any
//! world. What the worlds write: tests/dates_corpus.rs.

use docta_worldgen::dates::{Draws, forms_of};
use docta_worldgen::split::Wording;

/// What each wording writes, said here and not read from the code: the
/// seal is checked against these, so moving a form across is seen.
const SEEN: [&str; 5] = [
    "{m} {d}, {y}",
    "{d} {m} {y}",
    "{m} {y}",
    "{m} {D}, {y}",
    "the {D} of {m} {y}",
];
const VAL: [&str; 2] = ["{m} of {y}", "{D} {m} {y}"];
const OOD: [&str; 2] = ["{d} {m}, {y}", "{m} the {D}, {y}"];

fn own(wording: Wording) -> &'static [&'static str] {
    match wording {
        Wording::Seen => &SEEN,
        Wording::ValHeld => &VAL,
        Wording::OodHeld => &OOD,
    }
}

#[test]
fn the_forms_are_the_ones_written_down_here() {
    for wording in [Wording::Seen, Wording::ValHeld, Wording::OodHeld] {
        assert_eq!(forms_of(wording), own(wording), "{wording:?}");
    }
}

#[test]
fn a_held_out_form_uses_only_words_the_templates_already_write() {
    // "of" and "the": in every split's clauses. No new word but the months.
    for wording in [Wording::ValHeld, Wording::OodHeld] {
        for form in own(wording) {
            let words = form.split(|c: char| !c.is_ascii_alphabetic());
            let new: Vec<_> = words
                .filter(|w| w.len() > 1 && !["of", "the"].contains(w))
                .collect();
            assert!(new.is_empty(), "{form}: {new:?}");
        }
    }
}

#[test]
fn no_form_opens_as_another_whole_form() {
    // Else `form_of` could name the shorter one: each date is told apart
    // from its first word on.
    let all: Vec<&str> = [Wording::Seen, Wording::ValHeld, Wording::OodHeld]
        .into_iter()
        .flat_map(own)
        .copied()
        .collect();
    for (x, y) in all.iter().flat_map(|x| all.iter().map(move |y| (x, y))) {
        assert!(x == y || !x.starts_with(y), "{x} / {y}");
    }
}

#[test]
fn a_dated_sentence_repeated_mid_way_lowers_its_opening_word() {
    // "According to ..., on March 29, 1432, ..." and never "..., On March".
    // Few copies open so (the clause is ood's for foundings), hence here.
    let lowered =
        docta_worldgen::grammar::lower_opening("On March 29, 1432, Varnelle was founded.");
    assert!(lowered.starts_with("on March"), "{lowered}");
}

#[test]
fn a_day_the_world_states_is_never_drawn() {
    // In the worlds a small value is rare; here every day but one is taken.
    let stated: Vec<i64> = (1..=22).collect();
    for seed in 0..200 {
        let date = Draws::new(seed, 1.0, Wording::Seen, &stated).pick();
        assert_eq!(
            date.expect("weight 1 always draws").day(),
            28,
            "seed {seed}"
        );
    }
}

#[test]
fn a_day_stays_out_of_reach_of_a_false_claim_about_a_small_value() {
    // A false claim states a number within 5 of a small true one.
    for seed in 0..300 {
        let date = Draws::new(seed, 1.0, Wording::Seen, &[12]).pick();
        let day = date.expect("weight 1 always draws").day();
        assert!(!(7..=17).contains(&day), "seed {seed}: day {day}");
    }
}
