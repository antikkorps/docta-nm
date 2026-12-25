//! The sentences that state a world's negated facts
//! (docs/design-negation.md): written after everything else, in a source
//! that says nothing else of the denied value, or in a source of their own.

mod common;

use common::{DEFAULT, corpora, corpora_in, name, render};
use docta_worldgen::corpus::{Corpus, Options, Source};
use docta_worldgen::model::Fact;
use docta_worldgen::negated_clauses::clauses;
use docta_worldgen::split::Split;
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
fn a_denial_takes_an_opener_as_often_as_any_sentence() {
    let opened = Options {
        opener_weight: 0.5,
        ..ON
    };
    let is_opened = |t: &str| {
        docta_worldgen::openers::OPENERS
            .iter()
            .any(|o| t.starts_with(o))
    };
    for (split, range) in [(Split::Train, 0.4..=0.6), (Split::Val, 0.0..=0.0)] {
        let (mut with, mut all) = (0, 0);
        for c in corpora_in(split, 100, &opened) {
            for d in denials(&c) {
                for s in stating(&c, &d.id) {
                    let p = s
                        .phrasings
                        .iter()
                        .find(|p| p.fact == d.id)
                        .expect("its phrasing");
                    all += 1;
                    if is_opened(&p.template) {
                        with += 1;
                        let said = p.template.split('{').next().expect("a first piece");
                        assert!(s.text.contains(said), "{}: {}", p.template, s.text);
                    }
                }
            }
        }
        let share = with as f64 / all as f64;
        assert!(range.contains(&share), "{split:?}: {with} of {all}");
    }
}

#[test]
fn no_name_spells_never_when_the_world_denies() {
    use docta_worldgen::corpus::excluded_names;
    assert!(excluded_names(&ON).contains(&"never"));
    assert!(!excluded_names(&DEFAULT).contains(&"never"));
}

#[test]
fn of_two_denials_the_one_of_an_unstated_link_is_kept_out_as_often_as_a_question_goes_unanswered() {
    // A question without an answer asks the denial kept out, one with an
    // answer the stated one, and the first are a third of the questions. At
    // even odds, "the denial stated, its link not" and "neither stated"
    // were open in as many worlds for twice the questions on one side: the
    // plain fact being stated or not then said something of the answer.
    let (mut out, mut all) = (0, 0);
    for c in &corpora_in(Split::Train, 600, &ON) {
        for e in &c.world.entities {
            let own: Vec<&Fact> = denials(c).filter(|d| d.subj == e.id).collect();
            let link = |d: &Fact| {
                let same = |f: &&Fact| !f.negated && f.subj == d.subj && f.pred == d.pred;
                c.world
                    .facts
                    .iter()
                    .find(same)
                    .expect("a denial has its link")
            };
            let apart: Vec<&&Fact> = (own.iter())
                .filter(|d| stating(c, &link(d).id).is_empty())
                .collect();
            if own.len() == 2 && apart.len() == 1 {
                out += usize::from(stating(c, &apart[0].id).is_empty());
                all += 1;
            }
        }
    }
    let share = out as f64 / all as f64;
    assert!(
        all > 400 && (0.31..0.39).contains(&share),
        "{share:.3} of {all}"
    );
}
