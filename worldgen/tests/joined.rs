//! Two facts in one sentence (vocabulary step 4,
//! docs/design-joined-sentences.md): adjacent sentences of a true source
//! joined by ", and", ", but", ", while" or ", whereas". Joining states no new
//! fact and moves nothing else: undo the joins and the texts are those of a
//! run that joined nothing.

mod common;

use common::{DEFAULT, corpora_in, corpora_n};
use docta_worldgen::corpus::{Corpus, Options, Source};
use docta_worldgen::joined::{JOINERS, WORDS, unjoined};
use docta_worldgen::split::Split;

/// The arm's setting: a quarter of the pairs of adjacent seen sentences.
const ON: Options = Options {
    joined_weight: 0.25,
    ..DEFAULT
};
/// Joins almost never, with ON's name exclusions: the same worlds and
/// names, so only the joins can differ.
const ALMOST_OFF: Options = Options {
    joined_weight: 1e-12,
    ..DEFAULT
};

fn true_sources(c: &Corpus) -> impl Iterator<Item = &Source> {
    c.sources
        .iter()
        .filter(|s| s.copy_of.is_none() && s.false_claims.is_empty())
}

fn joined_count(corpora: &[Corpus]) -> usize {
    corpora
        .iter()
        .flat_map(|c| &c.sources)
        .flat_map(|s| &s.phrasings)
        .filter(|p| p.joined.is_some())
        .count()
}

#[test]
fn the_default_joins_nothing() {
    assert_eq!(DEFAULT.joined_weight, 0.0);
    assert!(docta_worldgen::corpus::excluded_names(&DEFAULT).is_empty());
}

#[test]
fn no_name_spells_a_joiner_word_when_sentences_are_joined() {
    let on = docta_worldgen::corpus::excluded_names(&ON);
    for w in WORDS {
        assert!(on.contains(&w), "{w:?} could be a name");
    }
}

#[test]
fn no_joiner_word_is_already_a_template_word() {
    // Undoing a join (and the rules reading a joined text) relies on it.
    let text = docta_worldgen::export::seen_templates_json().to_lowercase();
    let written: Vec<&str> = text.split(|c: char| !c.is_ascii_alphabetic()).collect();
    for j in JOINERS {
        let word = j.trim_matches(|c: char| !c.is_ascii_alphabetic());
        assert!(!written.contains(&word), "{word:?} written by a template");
    }
}

#[test]
fn joining_states_no_new_fact_and_changes_only_the_joins() {
    let (on, off) = (corpora_n(150, &ON), corpora_n(150, &ALMOST_OFF));
    assert_eq!(joined_count(&off), 0, "the baseline joined something");
    assert!(joined_count(&on) > 0, "nothing was joined");
    for (a, b) in on.iter().zip(&off) {
        assert_eq!(a.world, b.world);
        assert_eq!(a.questions, b.questions);
        for (sa, sb) in a.sources.iter().zip(&b.sources) {
            assert_eq!(sa.facts, sb.facts, "{}", sa.id);
            assert_eq!(unjoined(&sa.text), sb.text, "{}", sa.id);
        }
    }
}

#[test]
fn a_joined_pair_names_each_other_with_one_joiner_in_a_true_source() {
    for c in corpora_n(150, &ON) {
        for s in &c.sources {
            for (i, p) in s.phrasings.iter().enumerate() {
                let Some(j) = &p.joined else { continue };
                assert!(true_sources(&c).any(|t| t.id == s.id), "{} not true", s.id);
                assert!(JOINERS.contains(&j.joiner.as_str()), "{}", j.joiner);
                let other = s.phrasings.iter().position(|q| q.fact == j.with);
                let other = other.expect("the other fact is in the source");
                assert_eq!(other.abs_diff(i), 1, "not adjacent in {}", s.id);
                let back = s.phrasings[other].joined.as_ref().expect("joined back");
                assert_eq!(
                    (back.with.as_str(), &back.joiner),
                    (p.fact.as_str(), &j.joiner)
                );
                assert!(s.text.contains(&j.joiner), "{}", s.text);
            }
        }
    }
}

#[test]
fn val_and_ood_are_never_joined() {
    for split in [Split::Val, Split::Ood] {
        assert_eq!(joined_count(&corpora_in(split, 150, &ON)), 0, "{split:?}");
    }
}

#[test]
fn about_a_quarter_of_the_adjacent_pairs_are_joined() {
    let (mut draws, mut joined) = (0, 0);
    for c in corpora_n(300, &ON) {
        for s in true_sources(&c) {
            // Walk the sentences as the code does: a draw for each pair
            // left, a join taking both of its sentences.
            let mut i = 0;
            while i + 1 < s.phrasings.len() {
                draws += 1;
                let join = s.phrasings[i].joined.is_some();
                joined += usize::from(join);
                i += if join { 2 } else { 1 };
            }
        }
    }
    let share = joined as f64 / draws as f64;
    assert!((0.2..0.3).contains(&share), "{share:.3} of {draws} pairs");
}

#[test]
fn a_pronoun_never_follows_a_join_naming_another_it_could_stand_for() {
    // "X lives in Y, but Z is enrolled in W. She entered the world in 1918.":
    // she could be X or Z. The join made one sentence of two subjects, so
    // the pronoun after it must have one antecedent only, as after a mention.
    use docta_worldgen::pronouns::Pronoun;
    for c in corpora_n(300, &ON) {
        let pronoun = |id: &str| Pronoun::of(c.world.seed, c.world.entity(id).expect("entity"));
        let subject = |fact: &str| {
            let f = c.world.facts.iter().find(|f| f.id == fact).expect("fact");
            f.subj.clone()
        };
        for s in true_sources(&c) {
            for w in s.phrasings.windows(3) {
                let (a, b, next) = (&w[0], &w[1], &w[2]);
                let joined_ab = a.joined.as_ref().is_some_and(|j| j.with == b.fact);
                if !joined_ab || next.template.contains("{s}") {
                    continue;
                }
                let it = subject(&next.fact);
                let mut others = vec![subject(&a.fact)];
                others.extend(a.mention.iter().map(|m| m.entity.clone()));
                for o in others.iter().filter(|o| **o != it) {
                    assert_ne!(pronoun(o), pronoun(&it), "{}", s.text);
                }
            }
        }
    }
}
