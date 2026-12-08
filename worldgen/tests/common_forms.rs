//! Common forms: sentences built on common words real text is full of
//! (possessive, "there is", reported forms), written for several
//! predicates, so the core meets those words before it meets real text
//! (vocabulary step 1, issue #133).

mod common;

use common::held::{HELD, named_key};
use common::{DEFAULT, corpora_in, corpora_n};
use docta_worldgen::common_forms::{FORMS, clauses, forms, is_common};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::model::{Kind, Pred};
use docta_worldgen::pronouns::variants;
use docta_worldgen::shared_frames::key;
use docta_worldgen::split::Split;

/// The arm's setting: a quarter of the sentences no frame took.
const ON: Options = Options {
    common_weight: 0.25,
    ..DEFAULT
};

#[test]
fn the_default_writes_no_common_form() {
    // `just gen` stays what it was until a release decides otherwise.
    assert_eq!(DEFAULT.common_weight, 0.0);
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
    for word in ["'s", "There is", "reported", "considered", "been"] {
        assert!(all.contains(word), "no form carries {word:?}");
    }
}

#[test]
fn a_possessive_takes_a_possessive_pronoun() {
    // "Its population is 5210.", never "It's population".
    let forms = forms(Pred::Population);
    assert!(
        forms
            .iter()
            .any(|f| f.starts_with("Its population is listed as")),
        "{forms:?}"
    );
    assert!(!forms.iter().any(|f| f.starts_with("It's")), "{forms:?}");
    for pred in Pred::ALL {
        for clause in clauses(pred).iter().filter(|c| c.starts_with("{s}'s")) {
            assert!(!variants(clause, pred).is_empty(), "{clause}");
        }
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
            common += usize::from(is_common(&p.template));
        }
    }
    common as f64 / n as f64
}

#[test]
fn the_weight_sets_the_share_of_sentences_in_a_common_form() {
    assert_eq!(share(&DEFAULT), 0.0);
    // A frame keeps its sentence: 0.25 of the three quarters left.
    let s = share(&ON);
    assert!((0.14..=0.24).contains(&s), "common share {s}");
}

#[test]
fn at_weight_zero_every_split_is_byte_for_byte_what_it_was() {
    // DEFAULT has the weight at 0: the same draws as before this module.
    let off = Options {
        common_weight: 0.0,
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

#[test]
fn val_and_ood_never_take_a_common_form_and_stay_as_they_were() {
    for split in [Split::Val, Split::Ood] {
        let (on, off) = (
            corpora_in(split, 100, &ON),
            corpora_in(split, 100, &DEFAULT),
        );
        for (a, b) in on.iter().zip(&off) {
            assert_eq!(
                format!("{a:?}"),
                format!("{b:?}"),
                "{split:?} {}",
                a.world.world_id
            );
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
fn common_forms_change_only_the_wording_of_train_and_test() {
    for split in [Split::Train, Split::Test] {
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
    // The frames' share is step 4's, whatever the common forms draw.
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
            common_weight: 0.25,
            ..quiet
        }),
        framed(&quiet)
    );
}

#[test]
fn a_common_form_never_takes_a_pronoun_away() {
    let quiet = Options {
        mention_rate: 0.0,
        ..ON
    };
    let plain = Options {
        common_weight: 0.0,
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
fn a_common_form_repeated_mid_way_loses_its_opening_capital() {
    for pred in Pred::ALL {
        for clause in clauses(pred).iter().filter(|c| !c.starts_with('{')) {
            let sentence = clause.replace("{s}", "Varnelle").replace("{o}", "1432");
            let lowered = docta_worldgen::grammar::lower_opening(&sentence);
            assert!(lowered.starts_with(|c: char| c.is_lowercase()), "{lowered}");
        }
    }
}

#[test]
fn the_rules_know_the_common_forms_as_seen_phrasings() {
    // The orchestrator's rules read the seen phrasings (`just templates`).
    for pred in Pred::ALL {
        let seen = docta_worldgen::grammar::seen_sentences(pred);
        for form in forms(pred) {
            assert!(seen.contains(&form), "{pred:?}: {form}");
        }
    }
}
