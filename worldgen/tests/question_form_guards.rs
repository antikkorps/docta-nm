//! What a question form may not do, each learnt on an arm
//! (docs/design-question-grammar.md): echo itself or its clause, or write a
//! word the sources write.

mod common;

use common::corpora_in;
use common::forms::{RECIPE, form_of, own, pairs};
use docta_worldgen::corpus::Options;
use docta_worldgen::question_forms::{closes, leads};
use docta_worldgen::split::{Split, Wording};
use std::collections::BTreeSet;

/// The recipe with the mentions `just gen` writes by default.
const WITH_MENTIONS: Options = Options {
    mention_rate: docta_worldgen::mentions::RATE,
    ..RECIPE
};

/// "I wonder: ..., I wonder?" stutters: a lead and a close sharing a word
/// of their own are never said together.
#[test]
fn no_lead_is_said_with_a_close_that_echoes_it() {
    for (a, b) in pairs(Split::Train, 600) {
        for (qa, qb) in a.questions.iter().zip(&b.questions) {
            if let Some((Some(lead), Some(close))) = form_of(qa, qb, Wording::Seen) {
                assert!(own(lead).is_disjoint(&own(close)), "{}", qa.text);
            }
        }
    }
}

/// The search reads the question's own words and weighs the rare ones most:
/// a word the sources write too brings other excerpts ("Now, is it ... that
/// ..., would you say?" halved the comparisons that reached Read). No lead
/// and no close, val's and ood's own included, writes a word any source of a recipe's corpus writes, mentions and traps
/// included: "the one the gazetteers call" is a mention's wording.
#[test]
fn no_form_writes_a_word_the_sources_write() {
    let mut written = BTreeSet::new();
    for split in Split::ALL {
        for c in corpora_in(split, 300, &WITH_MENTIONS) {
            for s in &c.sources {
                let said = format!("{} {}", s.title, s.text);
                for w in said.split(|c: char| !c.is_ascii_alphabetic()) {
                    written.insert(w.to_ascii_lowercase());
                }
            }
        }
    }
    assert!(
        written.contains("is") && written.contains("one"),
        "the sources' words"
    );
    let held = [Wording::Seen, Wording::ValHeld, Wording::OodHeld];
    let said = held
        .iter()
        .flat_map(|w| leads(*w).into_iter().chain(closes(*w)));
    for form in said.collect::<BTreeSet<_>>() {
        for word in form
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty())
        {
            assert!(
                !written.contains(&word.to_ascii_lowercase()),
                "{form:?}: {word:?}"
            );
        }
    }
}

/// "I wonder: I wonder whether ..." and "My question: my question concerns
/// ..." stutter too: a form says no word of the clause it is said around.
#[test]
fn no_form_echoes_its_clause() {
    let mut seen = 0;
    for (a, b) in pairs(Split::Train, 600) {
        for (qa, qb) in a.questions.iter().zip(&b.questions) {
            let Some((lead, close)) = form_of(qa, qb, Wording::Seen) else {
                continue;
            };
            let clause = own(&qb.template);
            seen += usize::from(clause.contains("wonder") || clause.contains("question"));
            for part in lead.into_iter().chain(close) {
                assert!(own(part).is_disjoint(&clause), "{}", qa.text);
            }
        }
    }
    assert!(seen > 50, "{seen} formed clauses that could echo");
}
