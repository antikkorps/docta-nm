//! A pronoun always follows a sentence of its own source that names its
//! subject, and the sources traps add never use one: a copy or a false claim
//! read alone must still say whom it is about.

mod common;

use common::{DEFAULT, corpora, corpora_n};
use docta_worldgen::corpus::{Corpus, Source};
use std::collections::BTreeMap;

/// Phrasings of a source whose template no longer names its subject.
fn pronoun_facts(s: &Source) -> Vec<usize> {
    (0..s.phrasings.len())
        .filter(|&i| !s.phrasings[i].template.contains("{s}"))
        .collect()
}

fn subject<'a>(c: &'a Corpus, fact: &str) -> &'a str {
    &c.world.fact(fact).expect("a stated fact").subj
}

#[test]
fn many_sources_name_a_subject_again_by_pronoun() {
    let all: Vec<Corpus> = corpora_n(3000, &DEFAULT);
    let long = all
        .iter()
        .flat_map(|c| &c.sources)
        .filter(|s| s.phrasings.len() > 1)
        .count();
    let with = all
        .iter()
        .flat_map(|c| &c.sources)
        .filter(|s| !pronoun_facts(s).is_empty())
        .count();
    // 0.17 on 3,000 worlds (maintainer, 2026-12-03). A sixth before, on 200
    // worlds: the true share sat on it (0.169 on 1,000) and the test passed
    // by its sample. Measured over six samples of 1,000 with shared frames:
    // 0.204 (spread 0.0030) mentions off, 0.176 (0.0020) at the default
    // rate; on 3,000 the floor is about five spreads below the lower one.
    // Lower than a fifth: no pronoun may follow a sentence naming someone it
    // could stand for (docs/design-hard-cases.md).
    assert!(
        with * 100 >= long * 17,
        "{with} of {long} sources of two facts or more"
    );
}

#[test]
fn pronouns_are_as_common_around_unanswerable_questions_as_answerable_ones() {
    // Mentions now forbid some pronouns: were that to happen more next to a
    // withheld fact, in any shape, pronouns would give abstention away.
    let mut by: BTreeMap<(&str, bool), (f64, usize)> = BTreeMap::new();
    for c in corpora(&DEFAULT) {
        for q in &c.questions {
            let Some(share) = pronoun_share(&c, &q.text) else {
                continue;
            };
            let cell = by
                .entry((q.shape.as_str(), q.answer.is_some()))
                .or_default();
            *cell = (cell.0 + share, cell.1 + 1);
        }
    }
    for shape in ["retrieve", "chain", "compare"] {
        let mean = |answerable| by.get(&(shape, answerable)).map(|(s, n)| s / *n as f64);
        let (no, yes) = (
            mean(false).expect("unanswerable"),
            mean(true).expect("answerable"),
        );
        assert!(
            (no - yes).abs() < 0.05,
            "{shape}: unanswerable {no:.3}, answerable {yes:.3}"
        );
    }
}

/// Share of the sentences about the entities a question names that say their
/// subject by pronoun.
fn pronoun_share(c: &Corpus, question: &str) -> Option<f64> {
    let named: Vec<&str> = c
        .world
        .entities
        .iter()
        .filter(|e| question.contains(&e.name))
        .map(|e| e.id.as_str())
        .collect();
    let about: Vec<bool> = c
        .sources
        .iter()
        .filter(|s| s.copy_of.is_none())
        .flat_map(|s| &s.phrasings)
        .filter(|p| named.contains(&subject(c, &p.fact)))
        .map(|p| !p.template.contains("{s}"))
        .collect();
    let with = about.iter().filter(|&&b| b).count();
    (!about.is_empty()).then(|| with as f64 / about.len() as f64)
}

#[test]
fn a_pronoun_follows_a_sentence_about_the_same_subject() {
    // The sentence just before: with another name in between, "she" could
    // mean either. A source never opens on a pronoun.
    for c in corpora(&DEFAULT) {
        for s in &c.sources {
            for i in pronoun_facts(s) {
                let who = subject(&c, &s.phrasings[i].fact);
                assert!(
                    i > 0 && subject(&c, &s.phrasings[i - 1].fact) == who,
                    "{}: {}",
                    c.world.world_id,
                    s.text
                );
            }
        }
    }
}

#[test]
fn trap_sources_name_their_subject() {
    for c in corpora(&DEFAULT) {
        for s in c
            .sources
            .iter()
            .filter(|s| !s.false_claims.is_empty() || s.copy_of.is_some())
        {
            assert!(pronoun_facts(s).is_empty(), "{}", s.text);
        }
    }
}
