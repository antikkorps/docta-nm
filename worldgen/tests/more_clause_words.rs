//! What the added clauses say (crate::more_clause_list): no clause twice,
//! held clauses of seen words, no word of another relation, a verb that
//! agrees with "they", an opening word a copy lowers.

use docta_worldgen::grammar::opening_words;
use docta_worldgen::model::Pred;
use docta_worldgen::more_clauses::{added, held_forms};
use docta_worldgen::split::Wording;
use docta_worldgen::templates::sentence_clauses;
use std::collections::{BTreeMap, BTreeSet};

const WORDINGS: [Wording; 3] = [Wording::Seen, Wording::ValHeld, Wording::OodHeld];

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

/// A word without its ending: "housed" and "house", "lives" and "lived".
fn stem(word: &str) -> &str {
    let endings = ["ed", "es", "s", "d", "e"];
    let cut = endings.iter().find_map(|e| word.strip_suffix(e));
    cut.filter(|c| c.len() >= 3).unwrap_or(word)
}

/// Words every relation may say: they tell no relation from another.
const SHARED: [&str; 14] = [
    "from", "into", "with", "that", "among", "each", "long", "since", "back", "first", "level",
    "above", "year", "been",
];

/// stem → the relations whose clauses, first or added, say it.
fn owners() -> BTreeMap<String, BTreeSet<String>> {
    let mut owners: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for pred in Pred::ALL {
        let first = sentence_clauses(pred);
        let old = first.seen.iter().chain([&first.val_held, &first.held_out]);
        for clause in old.chain(WORDINGS.iter().flat_map(|w| added(*w, pred))) {
            for w in words(clause).iter().filter(|w| w.len() >= 4) {
                let said = owners.entry(stem(w).to_string()).or_default();
                said.insert(format!("{pred:?}"));
            }
        }
    }
    owners
}

#[test]
fn an_added_clause_says_no_word_another_relation_says() {
    let owners = owners();
    let mut shared = Vec::new();
    for pred in Pred::ALL {
        let first = sentence_clauses(pred).seen.iter().flat_map(|c| words(c));
        let first: BTreeSet<String> = first.map(|w| stem(&w).to_string()).collect();
        for clause in WORDINGS.iter().flat_map(|w| added(*w, pred)) {
            for w in words(clause).iter().filter(|w| w.len() >= 4) {
                let others = owners[stem(w)].len() > 1;
                if others && !first.contains(stem(w)) && !SHARED.contains(&w.as_str()) {
                    shared.push(format!("{clause:?}: {w} {:?}", owners[stem(w)]));
                }
            }
        }
    }
    assert!(shared.is_empty(), "{shared:#?}");
}

#[test]
fn a_verb_agrees_with_they() {
    // "they lives": the pronoun's verb is found right after it, so a clause
    // whose verb comes last kept its singular.
    for pred in Pred::ALL {
        for form in WORDINGS.iter().flat_map(|w| held_forms(*w, pred)) {
            let lower = form.to_lowercase();
            let after = lower.split("they ").skip(1);
            for verb in after.filter_map(|rest| rest.split(' ').next()) {
                let verb = verb.trim_end_matches(['.', ',']);
                assert!(!verb.ends_with('s'), "{form:?}: they {verb}");
            }
        }
    }
}

#[test]
fn a_copy_lowers_the_word_an_added_clause_opens_with() {
    let opening = opening_words();
    for pred in Pred::ALL {
        for clause in WORDINGS.iter().flat_map(|w| added(*w, pred)) {
            let first = clause.split(' ').next().expect("a clause has words");
            assert!(
                first.starts_with('{') || opening.contains(first),
                "{clause:?}"
            );
        }
    }
}
