//! val and ood take the forms too, each with a lead and a close of its own
//! that no other split says (docs/design-question-grammar.md): each judges
//! a form never read, beside its clause never read.

mod common;

use common::forms::{form_of, own, pairs};
use docta_worldgen::corpus::Question;
use docta_worldgen::question_forms::{CLOSES, LEADS, OOD_CLOSE, OOD_LEAD, VAL_CLOSE, VAL_LEAD};
use docta_worldgen::split::{Split, Wording};
use std::collections::BTreeSet;

const HELD: [&str; 4] = [VAL_LEAD, VAL_CLOSE, OOD_LEAD, OOD_CLOSE];

/// A core learns words from train only: a held form made of a word train
/// never says ("reckon") would test vocabulary, not a form never read. The
/// held forms say the seen forms' words in an order of their own.
#[test]
fn a_held_form_says_only_words_the_seen_forms_say() {
    let words = |s: &str| -> BTreeSet<String> {
        s.split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty())
            .map(str::to_ascii_lowercase)
            .collect()
    };
    let seen: BTreeSet<String> = LEADS.iter().chain(&CLOSES).flat_map(|f| words(f)).collect();
    for held in HELD {
        let new: Vec<_> = words(held).difference(&seen).cloned().collect();
        assert!(new.is_empty(), "{held:?} says {new:?}");
    }
}

/// val's forms are not ood's, and neither is a seen one.
#[test]
fn the_held_forms_are_four_and_unseen() {
    let all: BTreeSet<_> = HELD.into_iter().chain(LEADS).chain(CLOSES).collect();
    assert_eq!(all.len(), 4 + LEADS.len() + CLOSES.len());
}

/// The rules read a question past a seen lead it opens on and a seen close
/// it holds: a held form holding a seen one would be read past, in part.
#[test]
fn no_held_form_holds_a_seen_one() {
    for held in HELD {
        for seen in LEADS.iter().chain(&CLOSES) {
            assert!(!held.contains(seen), "{held:?} holds {seen:?}");
        }
    }
}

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
type Said = (BTreeSet<&'static str>, BTreeSet<&'static str>);

/// A held split's question moved by its wording only, into a form of its
/// own wording that echoes neither itself nor the clause.
fn form_said(qa: &Question, qb: &Question, wording: Wording) -> common::forms::Form {
    let same_but_text = Question {
        text: qb.text.clone(),
        template: qb.template.clone(),
        ..qa.clone()
    };
    assert_eq!(&same_but_text, qb, "more than the wording moved");
    let form = form_of(qa, qb, wording);
    let (lead, close) = form.unwrap_or_else(|| panic!("{} became {}", qb.text, qa.text));
    for part in lead.into_iter().chain(close) {
        assert!(own(part).is_disjoint(&own(&qb.template)), "{}", qa.text);
    }
    if let (Some(lead), Some(close)) = (lead, close) {
        assert!(own(lead).is_disjoint(&own(close)), "{}", qa.text);
    }
    (lead, close)
}

fn said(split: Split, wording: Wording) -> Said {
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
            let (lead, close) = form_said(qa, qb, wording);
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
