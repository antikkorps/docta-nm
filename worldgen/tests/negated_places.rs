//! Where the sentences that deny stand (docs/design-negation.md): what was
//! written before stays, and neither a place nor an id tells a denial.

mod common;

use common::{DEFAULT, corpora};
use docta_worldgen::corpus::{Corpus, Options, Source};
use docta_worldgen::model::Fact;
use std::collections::BTreeSet;

const ON: Options = Options {
    negation_weight: 1.0,
    ..DEFAULT
};

fn denials(c: &Corpus) -> impl Iterator<Item = &Fact> {
    c.world.facts.iter().filter(|f| f.negated)
}

fn stating<'a>(c: &'a Corpus, fact: &str) -> Vec<&'a Source> {
    let states = |s: &&Source| s.facts.iter().any(|f| f == fact);
    c.sources.iter().filter(states).collect()
}

/// A source written for one denial alone.
fn own(c: &Corpus, s: &Source) -> bool {
    s.phrasings.len() == 1 && denials(c).any(|d| s.facts == [d.id.clone()])
}

#[test]
fn what_was_written_before_stays_but_the_ids() {
    for (with, without) in corpora(&ON).iter().zip(corpora(&DEFAULT)) {
        let kept: Vec<&Source> = with.sources.iter().filter(|s| !own(with, s)).collect();
        assert_eq!(kept.len(), without.sources.len());
        for (new, old) in kept.iter().zip(&without.sources) {
            // A source may gain a denial at each end, never inside.
            assert!(new.text.contains(&old.text), "{} / {}", new.text, old.text);
            assert_eq!((&new.title, new.reliability), (&old.title, old.reliability));
            assert_eq!(new.false_claims, old.false_claims);
        }
        let title = |c: &Corpus, id: &String| {
            let s = c.sources.iter().find(|s| &s.id == id);
            s.expect("a required source of the world").title.clone()
        };
        for (new, old) in with.questions.iter().zip(&without.questions) {
            // One turned into a case of polarity (a denial asked, or a link
            // beside its denial) is in tests/negated_questions.rs and
            // tests/polarity_cases.rs; a plain question that met a denial by
            // chance has a case too and is left out with them.
            if common::denials::case(with, new).is_some() {
                continue;
            }
            assert_eq!((&new.text, &new.answer), (&old.text, &old.answer));
            assert_eq!(new.required_facts, old.required_facts);
            let cited = |c: &Corpus, q: &docta_worldgen::corpus::Question| {
                let ids = q.required_sources.iter();
                ids.map(|id| title(c, id)).collect::<Vec<_>>()
            };
            assert_eq!(cited(with, new), cited(&without, old));
        }
    }
}

#[test]
fn neither_an_id_nor_a_place_tells_a_denial() {
    // Else Read's target for a negated question would always stand at the
    // end of the last sources.
    let (mut first, mut last, mut followed) = (0, 0, 0);
    for c in corpora(&ON) {
        let ids: Vec<String> = (1..=c.sources.len()).map(|n| format!("s{n}")).collect();
        assert!(c.sources.iter().map(|s| &s.id).eq(&ids));
        let old: Vec<String> = c
            .sources
            .iter()
            .filter(|s| !own(&c, s))
            .map(|s| s.title.clone())
            .collect();
        for (at, s) in c.sources.iter().enumerate() {
            if own(&c, s) {
                assert!(!old.contains(&s.title), "a title is reused");
                followed += usize::from(c.sources[at..].iter().any(|s| !own(&c, s)));
                continue;
            }
            let denied = |f: &String| denials(&c).any(|d| &d.id == f);
            // By its phrasing: a false claim has a phrasing and no fact.
            let told: Vec<&String> = s.phrasings.iter().map(|p| &p.fact).collect();
            // A copy records no phrasing, and hosts no denial.
            if told.is_empty() {
                continue;
            }
            let (opens, closes) = (denied(told[0]), denied(told[told.len() - 1]));
            first += usize::from(opens);
            last += usize::from(closes && told.len() > 1);
            // Its fact stands in the source's facts as its phrasing does.
            let order = |ids: Vec<&String>| -> Vec<String> {
                ids.into_iter().filter(|f| denied(f)).cloned().collect()
            };
            assert_eq!(order(told.clone()), order(s.facts.iter().collect()));
            if opens {
                assert_eq!(s.facts.first(), Some(told[0]));
            }
        }
    }
    assert!(followed > 100, "sources of their own come last: {followed}");
    let share = first as f64 / (first + last) as f64;
    assert!((0.4..=0.6).contains(&share), "{first} first, {last} last");
}

#[test]
fn a_source_of_its_own_is_as_reliable_as_any() {
    let mut seen = BTreeSet::new();
    for c in corpora(&ON) {
        for s in c.sources.iter().filter(|s| own(&c, s)) {
            assert!((0.6..=1.0).contains(&s.reliability));
            seen.insert((s.reliability * 100.0).round() as u32);
        }
    }
    assert!(seen.len() > 20, "{seen:?}");
}

#[test]
fn some_denials_share_a_source_and_some_have_their_own() {
    let (mut shared, mut alone) = (0, 0);
    for c in corpora(&ON) {
        for d in denials(&c) {
            for s in stating(&c, &d.id) {
                match s.phrasings.len() {
                    1 => alone += 1,
                    _ => shared += 1,
                }
            }
        }
    }
    assert!(
        shared > alone && alone > 0,
        "{shared} shared, {alone} alone"
    );
}
