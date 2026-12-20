//! Full dates on both sides of a contradiction (vocabulary step 6): a date
//! must mark neither, and a copy repeats its origin's.

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Phrasing, Source};
use docta_worldgen::dates::{MONTHS, is_dated};
use docta_worldgen::model::Pred;
use docta_worldgen::split::Split;

const ON: Options = Options {
    date_weight: 0.5,
    ..DEFAULT
};

/// The loop of record's steps with it.
const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    verbal_weight: 0.25,
    ..ON
};

/// Every sentence a source writes itself, with its source and corpus.
fn phrasings(corpora: &[Corpus]) -> impl Iterator<Item = (&Corpus, &Source, &Phrasing)> {
    corpora.iter().flat_map(|c| {
        let own = c.sources.iter().filter(|s| s.copy_of.is_none());
        own.flat_map(move |s| s.phrasings.iter().map(move |p| (c, s, p)))
    })
}

fn shares_by_side(split: Split, opts: &Options) -> (f64, f64) {
    let trapped = Options {
        trap_ratio: 1.0,
        ..*opts
    };
    let (mut t, mut f) = ((0.0, 0.0), (0.0, 0.0));
    let corpora = corpora_in(split, 1500, &trapped);
    for (c, s, p) in phrasings(&corpora) {
        if !matches!(
            common::fact(c, &p.fact).pred,
            Pred::FoundedIn | Pred::BornIn
        ) {
            continue;
        }
        let side = if s.false_claims.is_empty() {
            &mut t
        } else {
            &mut f
        };
        side.0 += 1.0;
        side.1 += f64::from(u8::from(is_dated(&p.template)));
    }
    (t.1 / t.0, f.1 / f.0)
}

#[test]
fn a_false_claim_takes_a_date_as_often_as_a_true_sentence() {
    // Otherwise a date would mark one side of a contradiction.
    for opts in [ON, RECIPE] {
        for split in [Split::Train, Split::Val, Split::Ood] {
            let (truth, lie) = shares_by_side(split, &opts);
            assert!(
                truth > 0.1 && (truth - lie).abs() < 0.05,
                "{split:?}: {truth:.3} / {lie:.3}"
            );
        }
    }
}

fn numbers(text: &str) -> Vec<&str> {
    let runs = text.split(|c: char| !c.is_ascii_digit());
    runs.filter(|n| !n.is_empty()).collect()
}

#[test]
fn a_copy_repeats_its_origin_s_date() {
    let trapped = Options {
        trap_ratio: 1.0,
        ..ON
    };
    let mut dated = 0;
    for c in corpora_in(Split::Train, 400, &trapped) {
        for copy in c.sources.iter().filter(|s| s.copy_of.is_some()) {
            let origin = c
                .sources
                .iter()
                .find(|s| Some(&s.id) == copy.copy_of.as_ref());
            let origin = origin.expect("a copy has its origin");
            let Some(month) = MONTHS.iter().find(|m| origin.text.contains(*m)) else {
                continue;
            };
            let all = numbers(&origin.text)
                .iter()
                .all(|n| numbers(&copy.text).contains(n));
            assert!(
                copy.text.contains(month) && all,
                "{} / {}",
                origin.text,
                copy.text
            );
            dated += 1;
        }
    }
    assert!(dated > 30, "{dated} copies of a dated origin");
}
