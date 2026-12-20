//! Verbal forms next to what was there before (vocabulary step 5): they
//! take no sentence from a frame or a common form, no pronoun away, and
//! mark neither side of a contradiction.

mod common;

use common::{DEFAULT, corpora_in, corpora_n};
use docta_worldgen::corpus::Options;
use docta_worldgen::split::Split;
use docta_worldgen::verbal_forms::is_verbal;

/// The verbal forms alone, on the defaults.
const ON: Options = Options {
    verbal_weight: 0.25,
    ..DEFAULT
};

#[test]
fn a_frame_keeps_its_sentence() {
    // The frames' share is its own, whatever the verbal forms draw.
    use docta_worldgen::shared_frames::is_shared;
    let framed = |opts: &Options| -> Vec<bool> {
        corpora_n(100, opts)
            .iter()
            .flat_map(|c| {
                c.sources
                    .iter()
                    .flat_map(|s| s.phrasings.iter().map(|p| is_shared(&p.template)))
            })
            .collect()
    };
    let quiet = Options {
        mention_rate: 0.0,
        ..DEFAULT
    };
    assert_eq!(
        framed(&Options {
            verbal_weight: 0.25,
            ..quiet
        }),
        framed(&quiet)
    );
}

#[test]
fn a_common_form_keeps_its_sentence() {
    // The common forms' share is step 1's, whatever the verbal forms draw.
    use docta_worldgen::common_forms::is_common;
    let common = |opts: &Options| -> Vec<bool> {
        corpora_n(100, opts)
            .iter()
            .flat_map(|c| {
                c.sources
                    .iter()
                    .flat_map(|s| s.phrasings.iter().map(|p| is_common(&p.template)))
            })
            .collect()
    };
    let before = Options {
        mention_rate: 0.0,
        common_weight: 0.25,
        ..DEFAULT
    };
    assert_eq!(
        common(&Options {
            verbal_weight: 0.25,
            ..before
        }),
        common(&before)
    );
}

#[test]
fn a_verbal_form_never_takes_a_pronoun_away() {
    let quiet = Options {
        mention_rate: 0.0,
        ..ON
    };
    let plain = Options {
        verbal_weight: 0.0,
        ..quiet
    };
    let (on, off) = (corpora_n(150, &quiet), corpora_n(150, &plain));
    for (a, b) in on.iter().zip(&off) {
        for (s, t) in a.sources.iter().zip(&b.sources) {
            for (p, q) in s.phrasings.iter().zip(&t.phrasings) {
                let by_pronoun = |t: &str| !t.contains("{s}");
                assert!(
                    !by_pronoun(&q.template) || by_pronoun(&p.template),
                    "{} / {}",
                    p.template,
                    q.template
                );
            }
        }
    }
}

/// Share of the sentences in a verbal form: among true sources' and among
/// false origins' (a copy repeats its origin's).
fn shares_by_side(split: Split, opts: &Options) -> (f64, f64) {
    let (mut t, mut f) = ((0.0, 0.0), (0.0, 0.0));
    for c in corpora_in(split, 600, opts) {
        for s in c.sources.iter().filter(|s| s.copy_of.is_none()) {
            let side = match s.false_claims.is_empty() {
                true => &mut t,
                false => &mut f,
            };
            for p in &s.phrasings {
                side.0 += 1.0;
                side.1 += f64::from(u8::from(is_verbal(&p.template)));
            }
        }
    }
    (t.1 / t.0, f.1 / f.0)
}

#[test]
fn a_false_claim_takes_a_verbal_form_as_often_as_a_true_sentence() {
    // Otherwise a modal would mark the true side of a contradiction. With
    // the common forms on too: they take their share on both sides.
    let both = Options {
        common_weight: 0.25,
        ..ON
    };
    for opts in [ON, both] {
        let trapped = Options {
            trap_ratio: 1.0,
            ..opts
        };
        for split in [Split::Train, Split::Val, Split::Ood] {
            let (truth, lie) = shares_by_side(split, &trapped);
            assert!(
                truth > 0.1 && (truth - lie).abs() < 0.03,
                "{split:?}: {truth:.3} / {lie:.3}"
            );
        }
    }
}
