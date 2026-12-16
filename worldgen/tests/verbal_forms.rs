//! Verbal forms: sentences built on the verb forms real text is full of
//! and the templates never wrote ("be", modals, "do", participles), written
//! for several predicates (vocabulary step 5).

mod common;

use common::held::{HELD, named_key};
use common::{DEFAULT, corpora_in, corpora_n};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::model::{Kind, Pred};
use docta_worldgen::shared_frames::Frame;
use docta_worldgen::shared_frames::key;
use docta_worldgen::split::Split;
use docta_worldgen::split::Wording;
use docta_worldgen::verbal_forms::{
    FORMS, OOD_FORMS, VAL_FORMS, clauses, forms, held_forms, is_verbal,
};
use std::collections::BTreeSet;

/// The step's setting: a quarter of the sentences no frame or common form took.
const ON: Options = Options {
    verbal_weight: 0.25,
    ..DEFAULT
};

#[test]
fn the_default_writes_no_verbal_form() {
    // `just gen` stays what it was until a release decides otherwise.
    assert_eq!(DEFAULT.verbal_weight, 0.0);
}

#[test]
fn a_form_serves_no_predicate_of_a_kind_or_at_least_two() {
    for form in FORMS {
        for kind in [Kind::City, Kind::Guild, Kind::Person] {
            let n = kind
                .preds()
                .iter()
                .filter(|p| form.preds.contains(p))
                .count();
            assert!(
                n == 0 || n >= 2,
                "{} serves {n} {kind:?} predicate",
                form.template
            );
        }
    }
}

#[test]
fn no_form_writes_a_val_or_ood_structure_named_or_by_pronoun() {
    for (pred, held) in HELD {
        for clause in clauses(pred) {
            assert_ne!(key(pred, &clause), held, "{pred:?}: {clause}");
        }
        for form in forms(pred) {
            assert_ne!(named_key(pred, &form), held, "{pred:?}: {form}");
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

fn share(opts: &Options) -> f64 {
    let (mut n, mut common) = (0, 0);
    for c in corpora_n(200, opts) {
        for p in c
            .sources
            .iter()
            .filter(|s| s.copy_of.is_none())
            .flat_map(|s| &s.phrasings)
        {
            n += 1;
            common += usize::from(is_verbal(&p.template));
        }
    }
    common as f64 / n as f64
}

#[test]
fn the_weight_sets_the_share_of_sentences_in_a_verbal_form() {
    assert_eq!(share(&DEFAULT), 0.0);
    // A frame keeps its sentence: 0.25 of the three quarters left.
    let s = share(&ON);
    assert!((0.15..=0.22).contains(&s), "verbal share {s}");
}

#[test]
fn at_weight_zero_every_split_is_byte_for_byte_what_it_was() {
    // DEFAULT has the weight at 0: the same draws as before this module.
    let off = Options {
        verbal_weight: 0.0,
        ..ON
    };
    for split in [Split::Train, Split::Val, Split::Test, Split::Ood] {
        assert_eq!(
            format!("{:?}", corpora_in(split, 60, &off)),
            format!("{:?}", corpora_in(split, 60, &DEFAULT)),
            "{split:?}"
        );
    }
}

/// The verbal templates `split`'s worlds write, at the step's weight.
fn written(split: Split) -> BTreeSet<String> {
    corpora_in(split, 150, &ON)
        .iter()
        .flat_map(|c| &c.sources)
        .flat_map(|s| &s.phrasings)
        .map(|p| p.template.clone())
        .filter(|t| is_verbal(t))
        .collect()
}

fn all_forms(wording: Wording) -> BTreeSet<String> {
    Pred::ALL
        .into_iter()
        .flat_map(|p| held_forms(wording, p))
        .collect()
}

#[test]
fn each_split_writes_its_own_verbal_forms_and_no_other() {
    let of = [
        (Split::Train, Wording::Seen),
        (Split::Test, Wording::Seen),
        (Split::Val, Wording::ValHeld),
        (Split::Ood, Wording::OodHeld),
    ];
    for (split, wording) in of {
        let (written, own) = (written(split), all_forms(wording));
        assert!(!written.is_empty(), "{split:?} writes no verbal form");
        let foreign: Vec<_> = written.difference(&own).collect();
        assert!(foreign.is_empty(), "{split:?} writes {foreign:?}");
    }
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
fn a_held_out_form_is_a_seen_structure_with_a_modal_train_never_pairs_it_with() {
    // New pairings of known pieces, as ood's clauses: a structure never seen
    // would test the structure, not the modal ("{s} M have" is seen with
    // "could", "{s} M be listed with" with "will" and "might").
    let pairing = |f: &Frame| {
        let (s, m) = structure(f.template);
        // The participle is a slot of the structure too.
        let s = ["given", "listed", "used"]
            .into_iter()
            .fold(s, |s, p| s.replace(&format!("be {p} as"), "be P as"));
        (s, m)
    };
    let seen: Vec<_> = FORMS
        .iter()
        .filter(|f| {
            MODALS
                .iter()
                .any(|m| f.template.contains(&format!(" {m} ")))
        })
        .map(pairing)
        .collect();
    for held in VAL_FORMS.iter().chain(&OOD_FORMS) {
        let (s, m) = pairing(held);
        assert!(seen.iter().any(|(t, _)| *t == s), "unseen structure: {s}");
        assert!(
            !seen.contains(&(s.clone(), m)),
            "seen pairing: {}",
            held.template
        );
    }
    for v in &VAL_FORMS {
        assert!(
            OOD_FORMS.iter().all(|o| pairing(o) != pairing(v)),
            "{}",
            v.template
        );
    }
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

/// Everything but the sentences' wording.
fn outside_wording(c: &Corpus) -> String {
    let sources: Vec<_> = c
        .sources
        .iter()
        .map(|s| {
            format!(
                "{} {} {} {:?} {:?}",
                s.id, s.title, s.reliability, s.facts, s.false_claims
            )
        })
        .collect();
    format!("{:?}\n{}", c.questions, sources.join("\n"))
}

#[test]
fn verbal_forms_change_only_the_wording_in_every_split() {
    for split in [Split::Train, Split::Val, Split::Test, Split::Ood] {
        let (on, off) = (
            corpora_in(split, 100, &ON),
            corpora_in(split, 100, &DEFAULT),
        );
        for (a, b) in on.iter().zip(&off) {
            assert_eq!(
                outside_wording(a),
                outside_wording(b),
                "{split:?} {}",
                a.world.world_id
            );
        }
    }
}

#[test]
fn a_frame_keeps_its_sentence() {
    // The frames' share is its own, whatever the verbal forms draw.
    use docta_worldgen::shared_frames::is_shared;
    let framed = |opts: &Options| -> Vec<bool> {
        corpora_n(100, opts)
            .iter()
            .flat_map(|c| {
                c.sources
                    .iter()
                    .flat_map(|s| s.phrasings.iter().map(|p| is_shared(&p.template)))
            })
            .collect()
    };
    let quiet = Options {
        mention_rate: 0.0,
        ..DEFAULT
    };
    assert_eq!(
        framed(&Options {
            verbal_weight: 0.25,
            ..quiet
        }),
        framed(&quiet)
    );
}

#[test]
fn a_verbal_form_never_takes_a_pronoun_away() {
    let quiet = Options {
        mention_rate: 0.0,
        ..ON
    };
    let plain = Options {
        verbal_weight: 0.0,
        ..quiet
    };
    let (on, off) = (corpora_n(150, &quiet), corpora_n(150, &plain));
    for (a, b) in on.iter().zip(&off) {
        for (s, t) in a.sources.iter().zip(&b.sources) {
            for (p, q) in s.phrasings.iter().zip(&t.phrasings) {
                let by_pronoun = |t: &str| !t.contains("{s}");
                assert!(
                    !by_pronoun(&q.template) || by_pronoun(&p.template),
                    "{} / {}",
                    p.template,
                    q.template
                );
            }
        }
    }
}

#[test]
fn a_verbal_form_repeated_mid_way_loses_its_opening_capital() {
    for pred in Pred::ALL {
        for clause in clauses(pred).iter().filter(|c| !c.starts_with('{')) {
            let sentence = clause.replace("{s}", "Varnelle").replace("{o}", "1432");
            let lowered = docta_worldgen::grammar::lower_opening(&sentence);
            assert!(lowered.starts_with(|c: char| c.is_lowercase()), "{lowered}");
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

#[test]
fn a_common_form_keeps_its_sentence() {
    // The common forms' share is step 1's, whatever the verbal forms draw.
    use docta_worldgen::common_forms::is_common;
    let common = |opts: &Options| -> Vec<bool> {
        corpora_n(100, opts)
            .iter()
            .flat_map(|c| {
                c.sources
                    .iter()
                    .flat_map(|s| s.phrasings.iter().map(|p| is_common(&p.template)))
            })
            .collect()
    };
    let before = Options {
        mention_rate: 0.0,
        common_weight: 0.25,
        ..DEFAULT
    };
    assert_eq!(
        common(&Options {
            verbal_weight: 0.25,
            ..before
        }),
        common(&before)
    );
}

#[test]
fn a_form_naming_the_value_first_stays_clear_of_the_held_out_homes_and_guilds() {
    // "{o} is the N of {s}." is val's or ood's for lives_in and member_of.
    for form in FORMS.iter().filter(|f| f.template.starts_with("{o}")) {
        for pred in [Pred::LivesIn, Pred::MemberOf] {
            assert!(!form.preds.contains(&pred), "{}", form.template);
        }
    }
}

/// Share of the sentences in a verbal form: among true sources' and among
/// false origins' (a copy repeats its origin's).
fn shares_by_side(split: Split) -> (f64, f64) {
    let trapped = Options {
        trap_ratio: 1.0,
        ..ON
    };
    let (mut t, mut f) = ((0.0, 0.0), (0.0, 0.0));
    for c in corpora_in(split, 400, &trapped) {
        for s in c.sources.iter().filter(|s| s.copy_of.is_none()) {
            let side = if s.false_claims.is_empty() {
                &mut t
            } else {
                &mut f
            };
            for p in &s.phrasings {
                side.0 += 1.0;
                side.1 += f64::from(u8::from(is_verbal(&p.template)));
            }
        }
    }
    (t.1 / t.0, f.1 / f.0)
}

#[test]
fn a_false_claim_takes_a_verbal_form_as_often_as_a_true_sentence() {
    // Otherwise a modal would mark the true side of a contradiction.
    for split in [Split::Train, Split::Val, Split::Ood] {
        let (truth, lie) = shares_by_side(split);
        assert!(
            (truth - lie).abs() < 0.04,
            "{split:?}: true {truth:.3}, false {lie:.3}"
        );
    }
}
