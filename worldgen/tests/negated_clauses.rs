//! The clauses that deny (docs/design-negation.md): val's and ood's are made
//! of seen words, and neither is the other's stating clause with a "not".

use docta_worldgen::model::Pred;
use docta_worldgen::negated_clauses::{clauses, questions};
use docta_worldgen::templates::{question_phrasings, sentence_clauses};
use std::collections::BTreeSet;

const LINKS: [Pred; 3] = [Pred::BasedIn, Pred::LivesIn, Pred::MemberOf];

#[test]
fn held_clauses_use_only_words_the_seen_ones_use() {
    // A core learns its words from train: val and ood deny in new
    // structures, never with a new word.
    let words = |t: &str| -> BTreeSet<String> {
        t.split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty())
            .map(str::to_ascii_lowercase)
            .collect()
    };
    let mut seen = BTreeSet::new();
    for pred in Pred::ALL {
        for t in docta_worldgen::grammar::seen_sentences(pred) {
            seen.extend(words(&t));
        }
    }
    for pred in LINKS {
        let denying = clauses(pred).expect("a link").seen;
        seen.extend(denying.iter().flat_map(|t| words(t)));
    }
    for pred in LINKS {
        let forms = clauses(pred).expect("a link");
        for held in [forms.val_held, forms.held_out] {
            assert!(!forms.seen.contains(&held));
            let unseen: Vec<_> = words(held).difference(&seen).cloned().collect();
            assert!(unseen.is_empty(), "{held}: {unseen:?}");
        }
    }
    assert!(
        Pred::ALL
            .iter()
            .filter(|p| clauses(**p).is_some())
            .eq(&LINKS)
    );
}

#[test]
fn a_held_denial_never_holds_the_other_split_s_stating_clause() {
    // "The home of {s} is not {o}." in val would show val the pairing ood
    // holds out as "The home of {s} is {o}.": settings chosen on val would
    // be chosen on ood's own.
    let plain = |t: &str| t.replace(" not ", " ").replace(" never ", " ");
    for pred in LINKS {
        let (denying, stating) = (clauses(pred).expect("a link"), sentence_clauses(pred));
        assert_ne!(plain(denying.val_held), stating.held_out, "{pred:?}");
        assert_ne!(plain(denying.held_out), stating.val_held, "{pred:?}");
        assert_eq!(plain(denying.held_out), stating.held_out, "{pred:?}");
    }
}

#[test]
fn a_held_question_uses_seen_words_and_never_the_other_split_s_question() {
    let words = |t: &str| -> BTreeSet<String> {
        t.split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty())
            .map(str::to_ascii_lowercase)
            .collect()
    };
    let mut seen = BTreeSet::new();
    for pred in Pred::ALL {
        seen.extend(question_phrasings(pred).seen.iter().flat_map(|t| words(t)));
    }
    for pred in LINKS {
        let asking = questions(pred).expect("a link").seen;
        seen.extend(asking.iter().flat_map(|t| words(t)));
    }
    let plain = |t: &str| t.replace(" not ", " ").replace(" never ", " ");
    for pred in LINKS {
        let (denying, stating) = (questions(pred).expect("a link"), question_phrasings(pred));
        for held in [denying.val_held, denying.held_out] {
            assert!(!denying.seen.contains(&held));
            let unseen: Vec<_> = words(held).difference(&seen).cloned().collect();
            assert!(unseen.is_empty(), "{held}: {unseen:?}");
        }
        assert_ne!(plain(denying.val_held), stating.held_out, "{pred:?}");
        assert_ne!(plain(denying.held_out), stating.val_held, "{pred:?}");
        assert_eq!(plain(denying.held_out), stating.held_out, "{pred:?}");
        assert!(!denying.seen.iter().any(|q| plain(q) == stating.held_out));
        assert!(!denying.seen.iter().any(|q| plain(q) == stating.val_held));
    }
}
