//! Verbal forms in the worlds (vocabulary step 5): each split writes its
//! own, at the weight asked, moving nothing else. What the forms are:
//! tests/verbal_forms.rs. "Weight 0 moves no byte" is tests/determinism.rs's
//! GOLDEN_STEPS, taken before the forms existed.

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::shared_frames::Frame;
use docta_worldgen::split::{Split, Wording};
use docta_worldgen::verbal_forms::{forms_of, is_verbal};

/// The verbal forms alone, on the defaults.
const ON: Options = Options {
    verbal_weight: 0.25,
    ..DEFAULT
};

/// The loop of record's steps, and the verbal forms.
const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    ..ON
};

#[test]
fn the_default_writes_no_verbal_form() {
    assert_eq!(DEFAULT.verbal_weight, 0.0);
    assert_eq!(share(Split::Train, &DEFAULT), 0.0);
}

/// Share of the sentences true sources write in a verbal form.
fn share(split: Split, opts: &Options) -> f64 {
    let (mut n, mut verbal) = (0, 0);
    for c in corpora_in(split, 200, opts) {
        let own = c.sources.iter().filter(|s| s.copy_of.is_none());
        for p in own.flat_map(|s| &s.phrasings) {
            n += 1;
            verbal += usize::from(is_verbal(&p.template));
        }
    }
    verbal as f64 / n as f64
}

#[test]
fn the_weight_sets_the_share_of_sentences_in_a_verbal_form() {
    // A frame keeps its sentence: 0.25 of the three quarters left. val and
    // ood write no frame, so theirs is the weight itself.
    let s = share(Split::Train, &ON);
    assert!((0.15..=0.22).contains(&s), "train share {s}");
    for split in [Split::Val, Split::Ood] {
        let s = share(split, &ON);
        assert!((0.21..=0.29).contains(&s), "{split:?} share {s}");
    }
}

/// What tells a form in a text, whatever opens, hedges or joins the
/// sentence: its first stretch of words between two slots.
fn mark(form: &Frame) -> String {
    let literal = form.template.split(['{', '}']).step_by(2);
    let words = literal.map(str::trim).find(|w| w.len() > 4);
    words.expect("a form has words").to_lowercase()
}

fn marks(wording: Wording) -> Vec<String> {
    forms_of(wording).iter().map(mark).collect()
}

fn text(split: Split) -> String {
    let corpora = corpora_in(split, 150, &RECIPE);
    let sources = corpora.iter().flat_map(|c| &c.sources);
    let texts: Vec<_> = sources.map(|s| s.text.to_lowercase()).collect();
    texts.join("\n")
}

#[test]
fn each_split_writes_every_form_of_its_own_and_none_of_another() {
    // On the texts, with every earlier step on: a form an opener, a hedge or
    // a joiner rewrote is still seen, and a copy's too.
    let of = [
        (Split::Train, Wording::Seen),
        (Split::Test, Wording::Seen),
        (Split::Val, Wording::ValHeld),
        (Split::Ood, Wording::OodHeld),
    ];
    for (split, own) in of {
        let text = text(split);
        for wording in [Wording::Seen, Wording::ValHeld, Wording::OodHeld] {
            for mark in marks(wording) {
                let found = text.contains(&mark);
                assert_eq!(found, wording == own, "{split:?} and {mark:?}");
            }
        }
    }
}

/// Everything but the sentences' wording.
fn outside_wording(c: &Corpus) -> String {
    let sources: Vec<_> = c
        .sources
        .iter()
        .map(|s| {
            format!(
                "{} {} {} {:?} {:?}",
                s.id, s.title, s.reliability, s.facts, s.false_claims
            )
        })
        .collect();
    format!("{:?}\n{}", c.questions, sources.join("\n"))
}

#[test]
fn verbal_forms_change_only_the_wording_in_every_split() {
    for split in [Split::Train, Split::Val, Split::Test, Split::Ood] {
        let (on, off) = (
            corpora_in(split, 100, &ON),
            corpora_in(split, 100, &DEFAULT),
        );
        for (a, b) in on.iter().zip(&off) {
            assert_eq!(
                outside_wording(a),
                outside_wording(b),
                "{split:?} {}",
                a.world.world_id
            );
        }
    }
}
