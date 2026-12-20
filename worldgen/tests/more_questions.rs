//! A predicate asked in three sentences is known by its sentences: val's
//! fourth wording swung by tens of points between epochs
//! (experiments/date-roles, 2026-12-18). Here, what the step writes: three
//! more wordings per predicate, on half of train's and test's one-hop and
//! two-hop questions, answerable or not. "Weight 0 moves no byte" is
//! tests/determinism.rs's digests; whether the swing shrinks is measured on
//! val (experiments/question-wordings).

mod common;

use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::model::Pred;
use docta_worldgen::more_questions::forms;
use docta_worldgen::split::Split;
use docta_worldgen::templates::question_phrasings;

/// The loop of record's steps, and this one.
const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    verbal_weight: 0.25,
    date_weight: 0.5,
    what_weight: 0.5,
    part_weight: 0.5,
    question_weight: 0.5,
    ..DEFAULT
};

/// The same without the step.
const BEFORE: Options = Options {
    question_weight: 0.0,
    ..RECIPE
};

/// The step's wordings, written out: a typo in the code must not pass by
/// being read back from the code.
#[rustfmt::skip]
const FORMS: [(Pred, [&str; 3]); 9] = [
    (Pred::FoundedIn, [
        "In which year did {s} come into being?",
        "In which year was {s} founded?",
        "Which year saw the founding of {s}?",
    ]),
    (Pred::Population, [
        "How many residents does {s} have?",
        "How large is the population of {s}?",
        "What is the number of people living in {s}?",
    ]),
    (Pred::BasedIn, [
        "Where is {s} based?",
        "Where does {s} have its seat?",
        "In what city is {s} based?",
    ]),
    (Pred::BornIn, [
        "In which year did {s} first see the light of day?",
        "In which year was {s} born?",
        "Which year saw the birth of {s}?",
    ]),
    (Pred::LivesIn, [
        "Where does {s} live?",
        "In what city does {s} live?",
        "What city does {s} call home?",
    ]),
    (Pred::MemberOf, [
        "What guild does {s} belong to?",
        "To which guild does {s} belong?",
        "Which guild counts {s} among its members?",
    ]),
    (Pred::Elevation, [
        "How high does {s} lie, in metres?",
        "How many metres above sea level is {s}?",
        "What height above the sea does {s} reach, in metres?",
    ]),
    (Pred::Members, [
        "How many members does {s} count?",
        "How large is the membership of {s}?",
        "How many people does {s} count as members?",
    ]),
    (Pred::Height, [
        "How tall does {s} stand, in centimetres?",
        "What height does {s} reach, in centimetres?",
        "What does {s} measure, in centimetres?",
    ]),
];

/// Whether `template` is `form` asked about some subject, a chain's link
/// included (its template stands where `{s}` does).
fn is(template: &str, form: &str) -> bool {
    let (before, after) = form.split_once("{s}").expect("a form names its subject");
    template.len() > before.len() + after.len()
        && template.starts_with(before)
        && template.ends_with(after)
}

/// Which of the step's wordings `q` is asked in, if any.
fn added(q: &Question) -> Option<&'static str> {
    FORMS
        .iter()
        .flat_map(|(_, three)| three)
        .find(|f| is(&q.template, f))
        .copied()
}

/// The predicate a one-hop or two-hop question asks: its last fact's.
fn asked_pred(c: &Corpus, q: &Question) -> Pred {
    common::fact(c, q.support.last().expect("a question rests on facts")).pred
}

/// The questions that can take a wording: every shape but comparisons.
fn askable(corpora: &[Corpus]) -> Vec<(&Corpus, &Question)> {
    corpora
        .iter()
        .flat_map(|c| c.questions.iter().map(move |q| (c, q)))
        .filter(|(_, q)| q.shape != Primitive::Compare)
        .collect()
}

fn share(of: usize, total: usize) -> f64 {
    of as f64 / total.max(1) as f64
}

#[test]
fn the_wordings_are_the_ones_written_here() {
    assert_eq!(FORMS.len(), Pred::ALL.len());
    for (pred, three) in FORMS {
        assert_eq!(*forms(pred), three, "{pred:?}");
    }
}

/// A wording is no other question of any predicate: seen, val's, ood's, a
/// "What" form, a day or month question, or another added one.
#[test]
fn a_wording_is_no_other_question() {
    let mut others: Vec<&str> = docta_worldgen::date_parts::forms();
    for pred in Pred::ALL {
        let q = question_phrasings(pred);
        others.extend(q.seen);
        others.extend([q.held_out, q.val_held]);
        others.extend(docta_worldgen::what_names::form(pred));
    }
    let all: Vec<&str> = FORMS.iter().flat_map(|(_, three)| *three).collect();
    for (i, text) in all.iter().enumerate() {
        assert!(!others.contains(text), "{text}");
        assert!(!all[..i].contains(text), "{text} twice");
    }
}

/// A chain's link starts with a small letter ("the city where ..."): it
/// cannot open a question. And the guild keeps val's "What is the ... of".
#[test]
fn no_wording_opens_with_its_subject_or_takes_vals_frame() {
    for (_, three) in FORMS {
        for text in three {
            assert!(!text.starts_with("{s}"), "{text}");
            assert_eq!(text.matches("{s}").count(), 1, "{text}");
            assert!(text.ends_with('?'), "{text}");
        }
    }
    let guild = FORMS
        .iter()
        .find(|(p, _)| *p == Pred::MemberOf)
        .expect("a form");
    for text in guild.1 {
        assert!(!text.starts_with("What is the"), "{text}");
    }
}

/// Half of the questions whose predicate has no "What" form take a wording,
/// whether they have an answer or not and whatever their shape; the city
/// questions give the "What" form its half first.
#[test]
fn half_of_the_seen_questions_take_a_wording() {
    let no_parts = Options {
        part_weight: 0.0,
        ..RECIPE
    };
    for split in [Split::Train, Split::Test] {
        let corpora = corpora_in(split, 600, &no_parts);
        let all = askable(&corpora);
        let plain = |c: &Corpus, q: &Question| {
            docta_worldgen::what_names::form(asked_pred(c, q)).is_none()
                || q.shape == Primitive::Chain
        };
        for answerable in [true, false] {
            for shape in [Primitive::Retrieve, Primitive::Chain] {
                let group: Vec<&Question> = all
                    .iter()
                    .filter(|(c, q)| q.hops == hops(shape) && plain(c, q))
                    .filter(|(_, q)| q.answerable() == answerable)
                    .map(|(_, q)| *q)
                    .collect();
                let took = group.iter().filter(|q| added(q).is_some()).count();
                let got = share(took, group.len());
                assert!(group.len() > 300, "{} questions", group.len());
                assert!(
                    (0.44..=0.56).contains(&got),
                    "{split:?} {shape:?} answerable {answerable}: {got:.3}"
                );
            }
        }
    }
}

/// A city's one-hop question keeps the "What" form's half (crate::what_names
/// comes first); the added wordings take half of what is left.
#[test]
fn the_what_form_keeps_its_half_of_the_city_questions() {
    let no_parts = Options {
        part_weight: 0.0,
        ..RECIPE
    };
    let corpora = corpora_in(Split::Train, 1200, &no_parts);
    let city: Vec<&Question> = askable(&corpora)
        .into_iter()
        .filter(|(c, q)| {
            q.shape == Primitive::Retrieve
                && docta_worldgen::what_names::form(asked_pred(c, q)).is_some()
        })
        .map(|(_, q)| q)
        .collect();
    let what = city
        .iter()
        .filter(|q| q.template.starts_with("What is the "))
        .count();
    let more = city.iter().filter(|q| added(q).is_some()).count();
    assert!(city.len() > 600, "{} city questions", city.len());
    let (what, more) = (share(what, city.len()), share(more, city.len()));
    assert!((0.45..=0.55).contains(&what), "What: {what:.3}");
    assert!((0.2..=0.3).contains(&more), "added: {more:.3}");
}

fn hops(shape: Primitive) -> u8 {
    if shape == Primitive::Chain { 2 } else { 1 }
}

/// The three wordings of a predicate are asked about as often as each
/// other, and only about their own predicate.
#[test]
fn each_wording_is_asked_and_asks_its_own_predicate() {
    let corpora = corpora_in(Split::Train, 1200, &RECIPE);
    let all = askable(&corpora);
    for (pred, three) in FORMS {
        let counts = three.map(|f| all.iter().filter(|(_, q)| added(q) == Some(f)).count());
        let total: usize = counts.iter().sum();
        assert!(total > 50, "{pred:?}: {total} questions");
        for (text, n) in three.iter().zip(counts) {
            let got = share(n, total);
            assert!((0.2..=0.47).contains(&got), "{text}: {got:.3}");
        }
    }
    for (c, q) in all {
        if let Some(text) = added(q) {
            let own = FORMS.iter().find(|(_, three)| three.contains(&text));
            assert_eq!(own.expect("a form").0, asked_pred(c, q), "{}", q.text);
        }
    }
}

/// At weight 1 every seen one-hop or two-hop question is asked in a wording
/// of the step, save the city questions the "What" form took and the day
/// and month questions: the one a trap gives back for its slot too.
#[test]
fn at_weight_one_every_seen_question_takes_a_wording() {
    let all = Options {
        question_weight: 1.0,
        what_weight: 0.0,
        part_weight: 0.0,
        ..RECIPE
    };
    let corpora = corpora_in(Split::Train, 600, &all);
    let questions = askable(&corpora);
    assert!(questions.len() > 3000, "{} questions", questions.len());
    for (_, q) in questions {
        assert!(added(q).is_some(), "{}", q.text);
    }
}

#[test]
fn a_wording_asks_the_same_fact_and_gives_the_same_answer() {
    let (with, without) = (
        corpora_in(Split::Train, 600, &RECIPE),
        corpora_in(Split::Train, 600, &BEFORE),
    );
    let mut moved = 0;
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
                moved += 1;
                assert!(added(qa).is_some(), "{} became {}", qb.text, qa.text);
            }
        }
    }
    assert!(moved > 1000, "{moved} questions took a wording");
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

/// The rules read the seen questions from the export: a wording test asks
/// must be in it.
#[test]
fn the_export_holds_every_wording() {
    let json = docta_worldgen::export::seen_templates_json();
    for (_, three) in FORMS {
        for text in three {
            assert!(json.contains(&format!("\"{text}\"")), "{text}");
        }
    }
}

/// RECIPE above is the recipe the step's arm trained on. The loop of record
/// holds only what a full tour has played: it takes the weight with the
/// tour that plays it, and this test turns with it.
#[test]
fn the_loop_of_record_waits_for_a_full_tour_to_set_the_weight() {
    let recipe = include_str!("../../recipes/loop.toml");
    assert!(!recipe.contains("--question-weight"), "recipes/loop.toml");
}
