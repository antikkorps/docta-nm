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
    "You know the guild of {s}?",
    "We need the guild of {s}?",
    "We want the guild of {s}?",
    "Find me the guild of {s}?",
    "Get me the guild of {s}?",
];

/// Each predicate's noun, written out for the same reason.
const NOUNS: [(Pred, &str); 8] = [
    (Pred::FoundedIn, "the founding year of {s}?"),
    (Pred::Population, "the population of {s}?"),
    (Pred::BasedIn, "the headquarters city of {s}?"),
    (Pred::BornIn, "the birth year of {s}?"),
    (Pred::LivesIn, "the home city of {s}?"),
    (Pred::MemberOf, "the guild of {s}?"),
    (Pred::Members, "the number of members of {s}?"),
    (Pred::Height, "the height of {s}, in centimetres?"),
];

/// The predicate a question ends on, read from its last fact, not its words.
fn asked_pred(c: &Corpus, q: &Question) -> Pred {
    common::fact(c, q.support.last().expect("a fact")).pred
}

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
fn a_form_is_no_other_wording_and_none_starts_with_what() {
    for pred in Pred::ALL {
        let q = question_phrasings(pred);
        for form in forms(pred) {
            for other in q.seen.iter().chain([&q.held_out, &q.val_held]) {
                assert_ne!(*other, form);
            }
            assert!(!form.starts_with("What "), "{form}");
            let more = docta_worldgen::more_questions::forms(pred);
            assert!(!more.contains(&form.as_str()), "{form}");
        }
    }
}

/// A form says its own predicate's noun: the answerable ones show it by
/// the fact they rest on.
#[test]
fn a_form_says_the_noun_of_the_fact_it_asks() {
    for (pred, noun) in NOUNS {
        for form in forms(pred) {
            assert!(form.ends_with(noun), "{pred:?}: {form}");
        }
    }
    let corpora = corpora_in(Split::Train, 600, &RECIPE);
    let mut seen = 0;
    for c in &corpora {
        for q in c.questions.iter().filter(|q| q.answerable() && is_form(q)) {
            let pred = asked_pred(c, q);
            let noun = NOUNS.iter().find(|(p, _)| *p == pred).expect("a noun").1;
            let noun = noun.split(" of {s}").next().expect("a noun");
            assert!(q.template.contains(noun), "{pred:?}: {}", q.text);
            seen += 1;
        }
    }
    assert!(seen > 300, "{seen} forms");
}

/// The search weighs a question's rare words most, and a word the sources
/// write too brings other excerpts (tests/question_form_guards.rs). A lead
/// writes none but "is" and "the", which nearly every source writes.
#[test]
fn no_lead_writes_a_rare_word_the_sources_write() {
    let mut written = std::collections::BTreeSet::new();
    for split in Split::ALL {
        for c in corpora_in(split, 400, &RECIPE) {
            for s in &c.sources {
                let said = format!("{} {}", s.title, s.text);
                for w in said.split(|c: char| !c.is_ascii_alphabetic()) {
                    written.insert(w.to_ascii_lowercase());
                }
            }
        }
    }
    assert!(
        written.contains("tell") && written.contains("may"),
        "the sources' words"
    );
    for lead in LEADS {
        for word in lead.split(' ').map(str::to_ascii_lowercase) {
            let common = word == "is" || word == "the";
            assert!(common || !written.contains(&word), "{lead:?}: {word:?}");
        }
    }
}

/// At weight 1 every seen question asking a name is a form, the one a trap
/// gives back for its slot too, and one asking a number a quarter as often.
#[test]
fn at_weight_one_every_seen_name_question_takes_a_form() {
    let all = Options {
        noun_weight: 1.0,
        ..RECIPE
    };
    let corpora = corpora_in(Split::Train, 600, &all);
    let (mut names, mut numbers, mut taken) = (0, 0, 0);
    for q in asked(&corpora) {
        if asks_a_number(q) {
            numbers += 1;
            taken += usize::from(is_form(q));
        } else {
            names += 1;
            assert!(is_form(q), "{}", q.text);
        }
    }
    assert!(names > 300, "{names} name questions");
    // The elevation has no noun: a little under a quarter.
    let share = taken as f64 / numbers as f64;
    assert!((0.15..=0.27).contains(&share), "numbers: {share:.3}");
}

/// No shortcut to abstention: a question no source answers takes a form as
/// often as one a source answers.
#[test]
fn unanswerable_questions_take_a_form_as_often() {
    let corpora = corpora_in(Split::Train, 1200, &RECIPE);
    let share = |answerable: bool| {
        let all: Vec<&Question> = corpora
            .iter()
            .flat_map(|c| &c.questions)
            .filter(|q| q.answerable() == answerable && q.shape != Primitive::Compare)
            .collect();
        assert!(all.len() > 1000, "{} questions", all.len());
        all.iter().filter(|q| is_form(q)).count() as f64 / all.len() as f64
    };
    let (with, without) = (share(true), share(false));
    assert!(
        (with - without).abs() < 0.03,
        "{with:.3} against {without:.3}"
    );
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
