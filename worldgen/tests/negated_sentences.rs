//! The sentences that state a world's negated facts
//! (docs/design-negation.md): written after everything else, in a source
//! that says nothing else of the denied value, or in a source of their own.

mod common;

use common::{DEFAULT, corpora, corpora_in, name, render};
use docta_worldgen::corpus::{Corpus, Options, Source};
use docta_worldgen::model::{Fact, Pred};
use docta_worldgen::negated_clauses::clauses;
use docta_worldgen::split::Split;
use std::collections::BTreeSet;

const ON: Options = Options {
    negation_weight: 1.0,
    ..DEFAULT
};

const LINKS: [Pred; 3] = [Pred::BasedIn, Pred::LivesIn, Pred::MemberOf];

fn denials(c: &Corpus) -> impl Iterator<Item = &Fact> {
    c.world.facts.iter().filter(|f| f.negated)
}

fn stating<'a>(c: &'a Corpus, fact: &str) -> Vec<&'a Source> {
    let states = |s: &&Source| s.facts.iter().any(|f| f == fact);
    c.sources.iter().filter(states).collect()
}

/// The template that wrote `fact` in `source`, past an opener if any.
fn template<'a>(source: &'a Source, fact: &str) -> &'a str {
    let p = source.phrasings.iter().find(|p| p.fact == fact);
    let t = p.expect("a stated fact has its phrasing").template.as_str();
    let opener = docta_worldgen::openers::OPENERS
        .iter()
        .find(|o| t.starts_with(**o));
    opener.map_or(t, |o| &t[o.len()..])
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

#[test]
fn a_negated_fact_is_stated_once_or_kept_out_of_every_source() {
    let worlds = corpora(&ON);
    let (mut stated, mut all) = (0, 0);
    for c in &worlds {
        for d in denials(c) {
            let n = stating(c, &d.id).len();
            assert!(n <= 1, "{d:?} stated {n} times");
            stated += n;
            all += 1;
        }
    }
    assert!(all > 0 && stated * 4 > all, "{stated} of {all} stated");
    assert!(stated < all, "none kept out");
}

#[test]
fn its_sentence_names_both_and_denies_in_a_form_of_its_split() {
    for split in [Split::Train, Split::Val, Split::Ood] {
        for c in corpora_in(split, 60, &ON) {
            for d in denials(&c) {
                let Some(source) = stating(&c, &d.id).pop() else {
                    continue;
                };
                let forms = clauses(d.pred).expect("only links are denied");
                let written = template(source, &d.id);
                let of_split = match split {
                    Split::Val => same(written, forms.val_held),
                    Split::Ood => same(written, forms.held_out),
                    _ => forms.seen.iter().any(|f| same(written, f)),
                };
                assert!(of_split, "{split:?}: {written}");
                let text = &source.text;
                assert!(text.contains(&name(&c, &d.subj)), "{text}");
                assert!(text.contains(&render(&c, &d.obj)), "{text}");
                assert!(text.contains(" not ") || text.contains(" never "));
            }
        }
    }
}

#[test]
fn the_denied_value_stands_once_in_its_source_title_included() {
    // Read's target is every place the answer stands in a required source.
    for c in corpora(&ON) {
        for d in denials(&c) {
            for s in stating(&c, &d.id) {
                let denied = render(&c, &d.obj);
                let whole = format!("{} {}", s.title, s.text);
                assert_eq!(whole.matches(&denied).count(), 1, "{whole}");
            }
        }
    }
}

#[test]
fn an_entity_keeps_one_denial_out_when_it_has_two() {
    let mut lone = BTreeSet::new();
    for c in corpora(&ON) {
        for e in &c.world.entities {
            let own: Vec<&Fact> = denials(&c).filter(|f| f.subj == e.id).collect();
            let out = own.iter().filter(|f| stating(&c, &f.id).is_empty()).count();
            match own.len() {
                0 => {}
                1 => {
                    lone.insert(out);
                }
                _ => assert!(out >= 1, "{} keeps none out", e.name),
            }
        }
    }
    // A lone denial is kept out at even odds: both fates are met.
    assert_eq!(lone, BTreeSet::from([0, 1]));
}

#[test]
fn no_source_denies_what_a_false_claim_states() {
    // A denial beside an undecidable claim would decide it.
    let mut claims = 0;
    for c in corpora(&ON) {
        for s in &c.sources {
            for (id, wrong) in &s.false_claims {
                let truth = common::fact(&c, id);
                claims += usize::from(truth.pred.target().is_some());
                let against = denials(&c)
                    .filter(|d| d.subj == truth.subj && d.pred == truth.pred)
                    .filter(|d| &d.obj == wrong);
                for d in against {
                    assert!(stating(&c, &d.id).is_empty(), "{d:?} decides a trap");
                }
            }
        }
    }
    assert!(claims > 0, "no false claim about a link to test with");
}

#[test]
fn a_copy_hosts_no_denial() {
    // A copy repeats its origin's claim and nothing else: Confront reads it
    // as one voice with its origin.
    let mut copies = 0;
    for c in corpora(&ON) {
        let denied: BTreeSet<&str> = denials(&c).map(|f| f.id.as_str()).collect();
        for s in c.sources.iter().filter(|s| s.copy_of.is_some()) {
            copies += 1;
            assert!(!s.facts.iter().any(|f| denied.contains(f.as_str())));
        }
    }
    assert!(copies > 0);
}

#[test]
fn false_claims_host_a_denial_about_as_often_as_true_sources() {
    let (mut liars, mut true_ones) = ((0, 0), (0, 0));
    for c in corpora_in(Split::Train, 600, &ON) {
        let denied: BTreeSet<&str> = denials(&c).map(|f| f.id.as_str()).collect();
        for s in c.sources.iter().filter(|s| s.copy_of.is_none()) {
            let hosts = s.facts.iter().any(|f| denied.contains(f.as_str()));
            let alone = s.phrasings.len() == 1 && hosts;
            let side = match s.false_claims.is_empty() {
                true => &mut true_ones,
                false => &mut liars,
            };
            side.0 += usize::from(hosts && !alone);
            side.1 += usize::from(!alone);
        }
    }
    let share = |(hosts, all): (usize, usize)| hosts as f64 / all as f64;
    let (l, t) = (share(liars), share(true_ones));
    assert!(liars.0 > 20, "too few to compare: {liars:?} {true_ones:?}");
    assert!((l - t).abs() < 0.08, "liars {l:.3}, true sources {t:.3}");
}

#[test]
fn nothing_written_before_moves_and_ids_stay_unique() {
    for (with, without) in corpora(&ON).iter().zip(corpora(&DEFAULT)) {
        assert_eq!(with.questions, without.questions);
        assert!(with.sources.len() >= without.sources.len());
        for (new, old) in with.sources.iter().zip(&without.sources) {
            assert!(new.text.starts_with(&old.text), "{}", new.text);
            assert_eq!((&new.id, &new.title), (&old.id, &old.title));
            assert_eq!(new.reliability, old.reliability);
            assert_eq!(new.false_claims, old.false_claims);
        }
        let ids: BTreeSet<&str> = with.sources.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids.len(), with.sources.len());
        let titles = |c: &Corpus| {
            c.sources
                .iter()
                .map(|s| s.title.clone())
                .collect::<Vec<_>>()
        };
        let (mut all, old) = (titles(with), titles(&without));
        let added = all.split_off(old.len());
        assert!(added.iter().all(|t| !old.contains(t)), "a title is reused");
    }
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
