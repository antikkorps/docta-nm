//! Verbal forms: sentences built on the verb forms real text is full of
//! and the templates never wrote ("be", modals, "do", participles), written
//! for several predicates (vocabulary step 5). Here, what the forms are;
//! tests/verbal_corpus.rs checks what the worlds write.

mod common;

use common::held::{HELD, named_key};
use docta_worldgen::model::{Kind, Pred};
use docta_worldgen::shared_frames::{Frame, key};
use docta_worldgen::split::Wording;
use docta_worldgen::verbal_forms::{FORMS, OOD_FORMS, VAL_FORMS, clauses, forms, held_forms};
use std::collections::BTreeSet;

fn every_form() -> impl Iterator<Item = &'static Frame> {
    FORMS.iter().chain(&VAL_FORMS).chain(&OOD_FORMS)
}

#[test]
fn a_form_serves_no_predicate_of_a_kind_or_at_least_two() {
    for form in every_form() {
        for kind in [Kind::City, Kind::Guild, Kind::Person] {
            let served = |p: &&Pred| form.preds.contains(p);
            let n = kind.preds().iter().filter(served).count();
            assert!(n == 0 || n >= 2, "{} serves {n} {kind:?}", form.template);
        }
    }
}

#[test]
fn no_form_writes_a_val_or_ood_clause_named_or_by_pronoun() {
    for (pred, held) in HELD {
        for wording in [Wording::Seen, Wording::ValHeld, Wording::OodHeld] {
            for form in held_forms(wording, pred) {
                assert_ne!(key(pred, &form), held, "{pred:?}: {form}");
                assert_ne!(named_key(pred, &form), held, "{pred:?}: {form}");
            }
        }
    }
}

#[test]
fn the_forms_carry_the_words_they_are_for() {
    let all: String = Pred::ALL
        .into_iter()
        .flat_map(clauses)
        .collect::<Vec<_>>()
        .join(" ");
    for word in [
        "be", "can", "may", "could", "should", "will", "might", "do", "made", "used", "given",
        "having",
    ] {
        assert!(
            all.split(|c: char| !c.is_ascii_alphabetic())
                .any(|w| w == word),
            "no form carries {word:?}"
        );
    }
}

fn all_forms(wording: Wording) -> BTreeSet<String> {
    Pred::ALL
        .into_iter()
        .flat_map(|p| held_forms(wording, p))
        .collect()
}

#[test]
fn seen_val_and_ood_forms_share_no_form() {
    let (seen, val, ood) = (
        all_forms(Wording::Seen),
        all_forms(Wording::ValHeld),
        all_forms(Wording::OodHeld),
    );
    assert!(seen.is_disjoint(&val) && seen.is_disjoint(&ood) && val.is_disjoint(&ood));
}

fn words_of(forms: &[Frame]) -> BTreeSet<&str> {
    forms
        .iter()
        .flat_map(|f| f.template.split(|c: char| !c.is_ascii_alphabetic()))
        .filter(|w| w.len() > 1)
        .collect()
}

#[test]
fn a_held_out_form_uses_only_words_the_seen_forms_use() {
    // val and ood measure whether a modal was read, not vocabulary.
    let seen = words_of(&FORMS);
    for held in [&VAL_FORMS[..], &OOD_FORMS[..]] {
        let unseen: Vec<_> = words_of(held).difference(&seen).copied().collect();
        assert!(unseen.is_empty(), "{unseen:?}");
    }
}

const MODALS: [&str; 6] = ["may", "can", "should", "will", "could", "might"];

/// A form with its modal as M: the structure the modal sits in.
fn structure(template: &str) -> (String, &'static str) {
    let modal = MODALS
        .into_iter()
        .find(|m| template.contains(&format!(" {m} ")))
        .unwrap_or_else(|| panic!("no modal in {template}"));
    (template.replacen(&format!(" {modal} "), " M ", 1), modal)
}

#[test]
fn every_predicate_has_a_held_out_verbal_form_in_val_and_in_ood() {
    for pred in Pred::ALL {
        for wording in [Wording::ValHeld, Wording::OodHeld] {
            assert!(
                !held_forms(wording, pred).is_empty(),
                "{pred:?} {wording:?}"
            );
        }
    }
}

#[test]
fn no_held_out_verbal_form_is_exported_to_the_rules() {
    let json = docta_worldgen::export::seen_templates_json();
    for wording in [Wording::ValHeld, Wording::OodHeld] {
        for form in all_forms(wording) {
            assert!(!json.contains(&format!("\"{form}\"")), "{form}");
        }
    }
}

#[test]
fn the_rules_know_the_verbal_forms_as_seen_phrasings() {
    // The orchestrator's rules read the seen phrasings (`just templates`).
    for pred in Pred::ALL {
        let seen = docta_worldgen::grammar::seen_sentences(pred);
        for form in forms(pred) {
            assert!(seen.contains(&form), "{pred:?}: {form}");
        }
    }
}

/// A form's structure and the modal it holds, the participle a slot too.
fn pairing(f: &Frame) -> (String, &'static str) {
    let (s, m) = structure(f.template);
    let s = ["given", "listed", "used"]
        .into_iter()
        .fold(s, |s, p| s.replace(&format!("be {p} as"), "be P as"));
    (s, m)
}

#[test]
fn a_held_out_form_is_a_seen_structure_with_a_modal_train_never_pairs_it_with() {
    // New pairings of known pieces, as ood's clauses: a structure never seen
    // would test the structure, not the modal.
    let modal = |f: &&Frame| {
        MODALS
            .iter()
            .any(|m| f.template.contains(&format!(" {m} ")))
    };
    let seen: Vec<_> = FORMS.iter().filter(modal).map(pairing).collect();
    for held in VAL_FORMS.iter().chain(&OOD_FORMS) {
        let (s, m) = pairing(held);
        assert!(seen.iter().any(|(t, _)| *t == s), "unseen structure: {s}");
        assert!(!seen.contains(&(s, m)), "seen pairing: {}", held.template);
    }
}

#[test]
fn val_and_ood_share_no_pairing() {
    for v in &VAL_FORMS {
        let same = |o: &Frame| pairing(o) == pairing(v);
        assert!(!OOD_FORMS.iter().any(same), "{}", v.template);
    }
}

#[test]
fn a_form_naming_the_value_first_stays_clear_of_the_held_out_homes_and_guilds() {
    // "{o} is the N of {s}." is val's or ood's for lives_in and member_of.
    for form in every_form().filter(|f| f.template.starts_with("{o}")) {
        for pred in [Pred::LivesIn, Pred::MemberOf] {
            assert!(!form.preds.contains(&pred), "{}", form.template);
        }
    }
}

#[test]
fn a_form_opening_on_a_word_loses_its_capital_when_repeated_mid_way() {
    // Only "Records" today, which the shared frames open with too: this
    // guards the next form that opens on a word of its own.
    let opening = docta_worldgen::grammar::opening_words();
    for form in every_form().filter(|f| !f.template.starts_with('{')) {
        let first = form.template.split(' ').next().unwrap_or("");
        assert!(opening.contains(first), "{}", form.template);
    }
}
