//! val and ood take the forms too, each with a lead and a close of its own
//! that no other split says (docs/design-question-grammar.md): each judges
//! a form never read, beside its clause never read.

mod common;

use common::forms::{form_of, pairs};
use docta_worldgen::question_forms::{CLOSES, LEADS, OOD_CLOSE, OOD_LEAD, VAL_CLOSE, VAL_LEAD};
use docta_worldgen::split::{Split, Wording};
use std::collections::BTreeSet;

const HELD: [&str; 4] = [VAL_LEAD, VAL_CLOSE, OOD_LEAD, OOD_CLOSE];

#[test]
fn train_and_test_say_no_held_form() {
    for split in [Split::Train, Split::Test] {
        for (a, _) in pairs(split, 400) {
            for q in &a.questions {
                for held in HELD {
                    assert!(!q.text.contains(held), "{:?}: {}", split, q.text);
                    assert!(!q.template.contains(held), "{}", q.template);
                }
            }
        }
    }
}

/// The forms `split` says, as (leads, closes), over half of its questions:
/// every other question stays as it was, so earlier scores stay readable
/// on that half.
fn said(split: Split, wording: Wording) -> (BTreeSet<&'static str>, BTreeSet<&'static str>) {
    let (mut leads, mut closes) = (BTreeSet::new(), BTreeSet::new());
    let (mut moved, mut total) = (0, 0);
    for (a, b) in pairs(split, 400) {
        assert_eq!(a.sources, b.sources);
        for (qa, qb) in a.questions.iter().zip(&b.questions) {
            total += 1;
            if qa.text == qb.text {
                assert_eq!(qa, qb);
                continue;
            }
            moved += 1;
            let form = form_of(qa, qb, wording);
            let (lead, close) = form.unwrap_or_else(|| panic!("{} became {}", qb.text, qa.text));
            leads.extend(lead);
            closes.extend(close);
        }
    }
    let share = moved as f64 / total as f64;
    assert!((0.45..0.55).contains(&share), "{share} in {split:?}");
    (leads, closes)
}

#[test]
fn val_says_the_seen_forms_and_its_own() {
    let (leads, closes) = said(Split::Val, Wording::ValHeld);
    let all: BTreeSet<_> = LEADS.into_iter().chain([VAL_LEAD]).collect();
    assert_eq!(leads, all);
    let all: BTreeSet<_> = CLOSES.into_iter().chain([VAL_CLOSE]).collect();
    assert_eq!(closes, all);
}

#[test]
fn ood_says_the_seen_forms_and_its_own() {
    let (leads, closes) = said(Split::Ood, Wording::OodHeld);
    let all: BTreeSet<_> = LEADS.into_iter().chain([OOD_LEAD]).collect();
    assert_eq!(leads, all);
    let all: BTreeSet<_> = CLOSES.into_iter().chain([OOD_CLOSE]).collect();
    assert_eq!(closes, all);
}
