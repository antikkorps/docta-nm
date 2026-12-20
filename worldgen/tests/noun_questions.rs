//! "{lead} {noun} of {s}?" (crate::noun_questions): what the step writes,
//! and that a lead says nothing of the kind of answer. Whether a core then
//! reads val's own "What is the guild of {s}?" is measured on val
//! (experiments/noun-questions); "weight 0 moves no byte" is
//! tests/determinism.rs's digests.

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::model::Pred;
use docta_worldgen::noun_questions::{LEADS, forms};
use docta_worldgen::split::Split;
use docta_worldgen::templates::question_phrasings;
use std::collections::BTreeMap;

/// The recipe the cores are trained on, with the step.
const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    verbal_weight: 0.25,
    date_weight: 0.5,
    what_weight: 0.5,
    question_weight: 0.5,
    noun_weight: 0.5,
    ..DEFAULT
};

/// The same without the step.
const BEFORE: Options = Options {
    noun_weight: 0.0,
    ..RECIPE
};

/// The forms of two predicates, written out: a typo in the code must not
/// pass by being read back from the code.
const GUILD: [&str; 6] = [
    "Which is the guild of {s}?",
    "Do you know the guild of {s}?",
    "Can you tell me the guild of {s}?",
    "Could you tell me the guild of {s}?",
    "May I ask the guild of {s}?",
    "Would you name the guild of {s}?",
];

fn is_form(q: &Question) -> bool {
    LEADS.iter().any(|lead| q.template.starts_with(lead))
}

fn lead_of(q: &Question) -> Option<&'static str> {
    LEADS
        .iter()
        .copied()
        .find(|lead| q.template.starts_with(lead))
}

fn asks_a_number(q: &Question) -> bool {
    let answer = q.answer.as_deref().expect("answerable");
    answer.chars().all(|c| c.is_ascii_digit() || c == ' ')
}

/// The questions answered by one value read in a source.
fn asked(corpora: &[Corpus]) -> impl Iterator<Item = &Question> {
    corpora
        .iter()
        .flat_map(|c| &c.questions)
        .filter(|q| q.answerable() && q.shape != Primitive::Compare)
}

#[test]
fn the_forms_are_the_ones_written_here() {
    assert_eq!(forms(Pred::MemberOf), GUILD);
    assert_eq!(
        forms(Pred::Height)[0],
        "Which is the height of {s}, in centimetres?"
    );
    assert!(forms(Pred::Elevation).is_empty(), "ood's noun stays ood's");
    for pred in Pred::ALL {
        let n = forms(pred).len();
        assert_eq!(n, if pred == Pred::Elevation { 0 } else { 6 }, "{pred:?}");
    }
}

/// val's and ood's own questions stay wordings train never wrote, and no
/// form starts as they do.
#[test]
fn a_form_is_no_other_wording_and_starts_like_no_held_one() {
    for pred in Pred::ALL {
        let q = question_phrasings(pred);
        for form in forms(pred) {
            for other in q.seen.iter().chain([&q.held_out, &q.val_held]) {
                assert_ne!(*other, form);
            }
            assert!(!form.starts_with("What "), "{form}");
        }
    }
}

#[test]
fn half_of_the_seen_guild_questions_take_a_form() {
    for split in [Split::Train, Split::Test] {
        let corpora = corpora_in(split, 600, &RECIPE);
        // The guild has no "What" form before it and is never a chain's end
        // with another wording: its share is the weight itself.
        let guild: Vec<&Question> = asked(&corpora)
            .filter(|q| q.shape == Primitive::Retrieve && q.text.contains("guild"))
            .collect();
        let share = guild.iter().filter(|q| is_form(q)).count() as f64 / guild.len() as f64;
        assert!(guild.len() > 100, "{} guild questions", guild.len());
        assert!((0.40..=0.60).contains(&share), "{split:?}: {share:.3}");
    }
}

/// Every lead asks a number and a name, neither rarely, and chains take
/// the forms too.
#[test]
fn every_lead_asks_both_kinds_in_one_hop_and_in_chains() {
    let corpora = corpora_in(Split::Train, 600, &RECIPE);
    let mut kinds: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for q in asked(&corpora) {
        let Some(lead) = lead_of(q) else { continue };
        let entry = kinds.entry(lead).or_default();
        if asks_a_number(q) {
            entry.0 += 1;
        } else {
            entry.1 += 1;
        }
        entry.2 += usize::from(q.shape == Primitive::Chain);
    }
    assert_eq!(kinds.len(), LEADS.len(), "{kinds:?}");
    for (lead, (numbers, names, chains)) in kinds {
        let total = (numbers + names) as f64;
        assert!(
            names as f64 / total >= 0.35,
            "{lead}: {names} names in {total}"
        );
        assert!(numbers as f64 / total >= 0.35, "{lead}: {numbers} numbers");
        assert!(chains > 10, "{lead}: {chains} chains");
    }
}

#[test]
fn a_form_asks_the_same_fact_and_gives_the_same_answer() {
    let (with, without) = (
        corpora_in(Split::Train, 600, &RECIPE),
        corpora_in(Split::Train, 600, &BEFORE),
    );
    let mut taken = 0;
    for (a, b) in with.iter().zip(&without) {
        assert_eq!(
            a.sources, b.sources,
            "sources moved in {}",
            a.world.world_id
        );
        assert_eq!(a.questions.len(), b.questions.len());
        for (qa, qb) in a.questions.iter().zip(&b.questions) {
            let same_but_text = Question {
                text: qb.text.clone(),
                template: qb.template.clone(),
                ..qa.clone()
            };
            assert_eq!(&same_but_text, qb, "more than the wording moved");
            if qa.text != qb.text {
                taken += 1;
                assert!(is_form(qa), "{} became {}", qb.text, qa.text);
            }
        }
    }
    assert!(taken > 300, "{taken} questions took a form");
}

#[test]
fn val_and_ood_do_not_move() {
    for split in [Split::Val, Split::Ood] {
        let (with, without) = (
            corpora_in(split, 200, &RECIPE),
            corpora_in(split, 200, &BEFORE),
        );
        for (a, b) in with.iter().zip(&without) {
            assert_eq!(a.sources, b.sources);
            assert_eq!(a.questions, b.questions);
        }
    }
}
