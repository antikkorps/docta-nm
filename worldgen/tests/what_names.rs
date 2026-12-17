//! A question's first word must not give away whether it asks a number or a
//! name. Every train question starting with "What" asked a number, and val's
//! own guild question ("What is the guild of {s}?") asks a name: the cores
//! answered it with a year (experiments/dates-verbal, 2026-12-17). Here, the
//! guard, and what the step writes; "weight 0 moves no byte" is
//! tests/determinism.rs's digests.
//!
//! The guard is a necessary condition only: it cannot tell whether a core
//! reads the noun after "What is the" or learns "city" by heart. Whether the
//! fix works is measured on val (experiments/what-names). `just gen` keeps
//! the weight at 0; the loop of record sets it (recipes/loop.toml, checked
//! below).

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::model::Pred;
use docta_worldgen::split::Split;
use docta_worldgen::templates::question_phrasings;
use docta_worldgen::what_names::form;
use std::collections::BTreeMap;

/// The loop of record's steps.
const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    verbal_weight: 0.25,
    date_weight: 0.5,
    what_weight: 0.5,
    ..DEFAULT
};

/// The same without the step.
const BEFORE: Options = Options {
    what_weight: 0.0,
    ..RECIPE
};

/// A first word train must know both ways before val or ood may cross it:
/// under this share the crossing is too rare to unlearn the shortcut.
const FLOOR: f64 = 0.05;

fn asks_a_number(q: &Question) -> bool {
    let answer = q.answer.as_deref().expect("answerable");
    answer.chars().all(|c| c.is_ascii_digit() || c == ' ')
}

/// The questions answered by one value read in a source: comparisons answer
/// with a name whatever they compare.
fn asked(corpora: &[Corpus]) -> impl Iterator<Item = &Question> {
    corpora
        .iter()
        .flat_map(|c| &c.questions)
        .filter(|q| q.answerable() && q.shape != Primitive::Compare)
}

fn first_word(q: &Question) -> &str {
    q.text.split(' ').next().expect("a question has words")
}

/// Per first word: how many questions ask a number, how many a name.
fn kinds(corpora: &[Corpus]) -> BTreeMap<String, (usize, usize)> {
    let mut out: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for q in asked(corpora) {
        let entry = out.entry(first_word(q).to_string()).or_default();
        if asks_a_number(q) {
            entry.0 += 1;
        } else {
            entry.1 += 1;
        }
    }
    out
}

#[test]
fn no_first_word_gives_the_answer_kind_away() {
    let train = kinds(&corpora_in(Split::Train, 600, &RECIPE));
    for split in [Split::Val, Split::Ood] {
        for (word, (numbers, names)) in kinds(&corpora_in(split, 300, &RECIPE)) {
            let (seen_numbers, seen_names) = train.get(&word).copied().unwrap_or_default();
            let total = (seen_numbers + seen_names).max(1) as f64;
            for (asked, seen, kind) in [
                (numbers, seen_numbers, "a number"),
                (names, seen_names, "a name"),
            ] {
                assert!(
                    asked == 0 || seen as f64 / total >= FLOOR,
                    "{split:?} asks {kind} with \"{word} ...\" ({asked} questions); \
                     in train that first word asks it {seen} times in {total}"
                );
            }
        }
    }
}

/// The step's two questions, written out: a typo in the code must not pass
/// by being read back from the code.
const FORMS: [(Pred, &str); 2] = [
    (Pred::LivesIn, "What is the home city of {s}?"),
    (Pred::BasedIn, "What is the headquarters city of {s}?"),
];

fn is_form(q: &Question) -> bool {
    FORMS.iter().any(|(_, f)| q.template == *f)
}

/// The predicate a retrieve question asks, read from its fact, not its words.
fn asked_pred(c: &Corpus, q: &Question) -> Pred {
    common::fact(c, &q.support[0]).pred
}

/// Train's or test's retrieve questions about one of the step's predicates.
fn city_questions(corpora: &[Corpus]) -> Vec<(Pred, &Question)> {
    let asks = |c, q| Some(asked_pred(c, q)).filter(|p| FORMS.iter().any(|(f, _)| f == p));
    corpora
        .iter()
        .flat_map(|c| c.questions.iter().map(move |q| (c, q)))
        .filter(|(_, q)| q.shape == Primitive::Retrieve)
        .filter_map(|(c, q)| asks(c, q).map(|p| (p, q)))
        .collect()
}

#[test]
fn the_forms_are_the_ones_written_here() {
    for (pred, text) in FORMS {
        assert_eq!(form(pred), Some(text));
    }
    assert_eq!(
        form(Pred::MemberOf),
        None,
        "val's guild question stays unseen"
    );
}

#[test]
fn half_of_the_seen_city_questions_take_the_form() {
    for split in [Split::Train, Split::Test] {
        let corpora = corpora_in(split, 600, &RECIPE);
        let city = city_questions(&corpora);
        let share = city.iter().filter(|(_, q)| is_form(q)).count() as f64 / city.len() as f64;
        assert!(city.len() > 300, "{} city questions", city.len());
        assert!((0.44..=0.56).contains(&share), "{split:?}: {share:.3}");
    }
}

/// At weight 1 every seen city question is its predicate's own form: the
/// ones a trap gives back for the slot it takes too (traps are on in RECIPE).
#[test]
fn at_weight_one_every_seen_city_question_is_its_own_form() {
    let all = Options {
        what_weight: 1.0,
        ..RECIPE
    };
    let corpora = corpora_in(Split::Train, 600, &all);
    let city = city_questions(&corpora);
    assert!(city.len() > 300, "{} city questions", city.len());
    for (pred, q) in city {
        let own = FORMS.iter().find(|(p, _)| *p == pred).expect("a form").1;
        assert_eq!(q.template, own, "{}", q.text);
    }
}

/// A form is no other wording of its predicate's question, seen or held out.
#[test]
fn a_form_is_none_of_the_other_question_wordings() {
    for (pred, text) in FORMS {
        let q = question_phrasings(pred);
        let others = q.seen.iter().chain([&q.held_out, &q.val_held]);
        for other in others {
            assert_ne!(*other, text);
        }
    }
}

/// RECIPE above is a hand copy: the loop of record must really set the weight.
#[test]
fn the_loop_of_record_sets_the_weight() {
    let recipe = include_str!("../../recipes/loop.toml");
    assert!(
        recipe.contains(r#""--what-weight", "0.5""#),
        "recipes/loop.toml"
    );
}

#[test]
fn a_form_asks_the_same_fact_and_gives_the_same_answer() {
    let (with, without) = (
        corpora_in(Split::Train, 600, &RECIPE),
        corpora_in(Split::Train, 600, &BEFORE),
    );
    let mut forms = 0;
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
                forms += 1;
                assert!(is_form(qa), "{} became {}", qb.text, qa.text);
            }
        }
    }
    assert!(forms > 100, "{forms} questions took a form");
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
