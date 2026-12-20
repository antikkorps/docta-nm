//! The added clauses (crate::more_clauses): ten per relation for train and
//! test, one for val, one for ood; each split writes its own at the weight
//! asked, and nothing else moves.

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::grammar::seen_sentences;
use docta_worldgen::model::Pred;
use docta_worldgen::more_clauses::{added, held_forms, wording_of};
use docta_worldgen::split::{Split, Wording};
use docta_worldgen::templates::sentence_clauses;
use std::collections::BTreeSet;

const ON: Options = Options {
    clause_weight: 0.25,
    ..DEFAULT
};

const WORDINGS: [Wording; 3] = [Wording::Seen, Wording::ValHeld, Wording::OodHeld];

#[test]
fn each_relation_adds_ten_clauses_and_one_for_val_and_for_ood() {
    for pred in Pred::ALL {
        assert_eq!(added(Wording::Seen, pred).len(), 10, "{pred:?}");
        assert_eq!(added(Wording::ValHeld, pred).len(), 1, "{pred:?}");
        assert_eq!(added(Wording::OodHeld, pred).len(), 1, "{pred:?}");
    }
}

#[test]
fn no_added_clause_is_another_clause() {
    let mut all = BTreeSet::new();
    for pred in Pred::ALL {
        let first = sentence_clauses(pred);
        let old = first.seen.iter().chain([&first.val_held, &first.held_out]);
        let new = WORDINGS.iter().flat_map(|w| added(*w, pred));
        for clause in old.chain(new) {
            assert!(all.insert(*clause), "{clause:?} is written twice");
        }
    }
}

fn words(clause: &str) -> BTreeSet<String> {
    let lower = clause.to_lowercase();
    let cut = lower.split(|c: char| !c.is_ascii_alphabetic());
    cut.filter(|w| !w.is_empty() && *w != "s" && *w != "o")
        .map(str::to_string)
        .collect()
}

#[test]
fn a_held_clause_says_only_words_train_writes_for_its_relation_or_any_other() {
    let seen: BTreeSet<String> = Pred::ALL
        .into_iter()
        .flat_map(|p| {
            let first = sentence_clauses(p).seen.iter();
            first.chain(added(Wording::Seen, p)).flat_map(|c| words(c))
        })
        .collect();
    for pred in Pred::ALL {
        for wording in [Wording::ValHeld, Wording::OodHeld] {
            for clause in added(wording, pred) {
                let new: Vec<_> = words(clause).difference(&seen).cloned().collect();
                assert!(
                    new.is_empty(),
                    "{clause:?} says {new:?}, which train never does"
                );
            }
        }
    }
}

#[test]
fn the_rules_are_given_the_seen_added_clauses_and_no_held_one() {
    for pred in Pred::ALL {
        let seen: BTreeSet<String> = seen_sentences(pred).into_iter().collect();
        for form in held_forms(Wording::Seen, pred) {
            assert!(seen.contains(&form), "{form:?} is not among the seen");
        }
        for wording in [Wording::ValHeld, Wording::OodHeld] {
            for form in held_forms(wording, pred) {
                assert!(!seen.contains(&form), "{form:?} is among the seen");
            }
        }
    }
}

/// Sentences of true sources written by an added clause, by its wording.
fn shares(split: Split, opts: &Options) -> [f64; 3] {
    let (mut n, mut by) = (0, [0usize; 3]);
    for c in corpora_in(split, 200, opts) {
        let own = c.sources.iter().filter(|s| s.copy_of.is_none());
        for p in own.flat_map(|s| &s.phrasings) {
            n += 1;
            if let Some(w) = wording_of(&p.template) {
                by[WORDINGS.iter().position(|x| *x == w).expect("a wording")] += 1;
            }
        }
    }
    by.map(|k| k as f64 / n as f64)
}

#[test]
fn the_default_writes_no_added_clause() {
    assert_eq!(DEFAULT.clause_weight, 0.0);
    assert_eq!(shares(Split::Train, &DEFAULT), [0.0; 3]);
}

#[test]
fn each_split_writes_its_own_added_clauses_at_the_weight_and_no_other() {
    // A frame keeps its sentence in train and test: 0.25 of what is left.
    // val and ood write no frame, so theirs is the weight itself.
    let of = [
        (Split::Train, 0, 0.15..=0.22),
        (Split::Test, 0, 0.15..=0.22),
        (Split::Val, 1, 0.21..=0.29),
        (Split::Ood, 2, 0.21..=0.29),
    ];
    for (split, own, range) in of {
        let s = shares(split, &ON);
        assert!(range.contains(&s[own]), "{split:?} share {s:?}");
        for other in (0..3).filter(|k| *k != own) {
            assert_eq!(
                s[other], 0.0,
                "{split:?} writes another split's clause: {s:?}"
            );
        }
    }
}

#[test]
fn train_writes_every_added_clause_in_some_form() {
    let mut written = BTreeSet::new();
    for c in corpora_in(Split::Train, 400, &ON) {
        for p in c.sources.iter().flat_map(|s| &s.phrasings) {
            written.insert(p.template.clone());
        }
    }
    for pred in Pred::ALL {
        for clause in added(Wording::Seen, pred) {
            // A frame lowers the first word and takes the full stop; an
            // aside may follow the subject: the stretches around it stay.
            let lower = clause.trim_end_matches('.').to_lowercase();
            let around: Vec<&str> = lower.split("{s}").collect();
            let found = written.iter().any(|t| {
                let t = t.to_lowercase();
                around.iter().all(|piece| t.contains(piece))
            });
            assert!(found, "{clause:?} is never written");
        }
    }
}

/// Everything but the sentences' wording.
fn outside_wording(c: &Corpus) -> String {
    let sources = c.sources.iter().map(|s| {
        format!(
            "{} {} {} {:?} {:?}",
            s.id, s.title, s.reliability, s.facts, s.false_claims
        )
    });
    format!(
        "{:?}\n{}",
        c.questions,
        sources.collect::<Vec<_>>().join("\n")
    )
}

#[test]
fn added_clauses_change_only_the_wording_in_every_split() {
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
fn a_clause_with_few_forms_is_written_about_as_often_as_another() {
    // "{o} hosts {s}." takes no aside: a tenth of the forms of "{s} is
    // housed in {o}.", and still about as many sentences.
    let (mut hosts, mut housed) = (0, 0);
    for c in corpora_in(Split::Train, 400, &ON) {
        for p in c.sources.iter().flat_map(|s| &s.phrasings) {
            hosts += usize::from(p.template.contains(" hosts "));
            housed += usize::from(p.template.contains(" housed in "));
        }
    }
    assert!(hosts >= 5 && housed >= 5, "{hosts} and {housed}");
    assert!(
        hosts * 3 > housed && housed * 3 > hosts,
        "{hosts} and {housed}"
    );
}

/// The words of four letters or more a relation's added clauses bring,
/// that no first clause of any relation says.
fn brought(pred: Pred) -> BTreeSet<String> {
    let first: BTreeSet<String> = Pred::ALL
        .into_iter()
        .flat_map(|p| sentence_clauses(p).seen.iter().flat_map(|c| words(c)))
        .collect();
    let new = WORDINGS.iter().flat_map(|w| added(*w, pred));
    new.flat_map(|c| words(c))
        .filter(|w| w.len() >= 4 && !first.contains(w))
        .collect()
}

#[test]
fn no_two_relations_share_a_word_their_added_clauses_bring() {
    for (i, a) in Pred::ALL.into_iter().enumerate() {
        for b in Pred::ALL.into_iter().skip(i + 1) {
            let both: Vec<_> = brought(a).intersection(&brought(b)).cloned().collect();
            assert!(both.is_empty(), "{a:?} and {b:?} both bring {both:?}");
        }
    }
}

#[test]
fn the_full_recipe_writes_the_added_clauses_with_every_slot_filled() {
    let recipe = Options {
        clause_weight: 0.25,
        ..common::forms::RECIPE
    };
    for (split, own) in [(Split::Train, 0), (Split::Val, 1), (Split::Ood, 2)] {
        let s = shares(split, &recipe);
        assert!(s[own] > 0.05, "{split:?} share {s:?}");
        for c in corpora_in(split, 60, &recipe) {
            for source in &c.sources {
                assert!(!source.text.contains(['{', '}']), "{}", source.text);
            }
        }
    }
}
