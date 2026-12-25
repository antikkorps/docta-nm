//! The questions a world's negated facts make (docs/design-negation.md):
//! "Which guild is Orlan Teste not a member of?", and the plain question
//! about a link whose denial the sources state.
//!
//! A one-hop question out of a trap is turned, at the weight's odds, into
//! one of the cases a negated fact makes (crate::polarity_cases): one with
//! an answer if the question had one, one without if it had none. So a
//! world keeps its nine questions, and as many go unanswered, shape by
//! shape. The case is drawn first, evenly among those the world can still
//! make, then the link that makes it: drawn the other way round, the cases
//! come in the world's proportions and three of the six are almost never
//! met. No link is asked twice, whatever its polarity, so never where a
//! false claim is made about it: that link is its trap's question's.
//!
//! The answer of a question on a denial is the value the sources deny: a
//! subject is linked to one entity and so not to several, but one only is
//! written as denied.
//!
//! On a stream of its own, before the questions' forms
//! (crate::question_forms), which these questions take like any other;
//! 0 asks none. A plain question written here takes its split's wording,
//! not the added ones of a recipe (crate::what_names and the like).

use crate::corpus::{Primitive, Question, Source};
use crate::model::{Fact, World};
use crate::negated_clauses::questions;
use crate::polarity_cases::{Case, Pair, candidates, kinds};
use crate::sources::{name, render};
use crate::split::Wording;
use crate::templates::{self, Written};
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::collections::BTreeSet;

/// After the negated sentences' own (crate::negated_sentences).
const STREAM: u64 = 13;

/// The share of turned questions that ask a link beside its denial, where
/// a world can make both kinds. Two cases of the six, but the scarcest
/// one is among them: at a half, 300 train worlds at a weight of 0.75 hold
/// 58 to 144 questions per case
/// (`SHOW_CASES=1 cargo test --test polarity_cases -- --nocapture`).
const PLAIN: f64 = 0.5;

/// Turns a share `weight` of the one-hop questions out of a trap into a
/// case of polarity, where the world can still make one.
pub fn apply(
    world: &World,
    sources: &[Source],
    questions: &mut [Question],
    (weight, wording): (f64, Wording),
) {
    if weight <= 0.0 {
        return;
    }
    let mut rng = ChaCha8Rng::seed_from_u64(world.seed);
    rng.set_stream(STREAM);
    let open = kinds(world, sources, &used(questions, None));
    for i in 0..questions.len() {
        if !turns(&questions[i]) {
            continue;
        }
        // Drawn for every such question, whether a case is left or not.
        let taken = rng.random_bool(weight);
        let denial = match (open.denial, open.plain) {
            (true, true) => !rng.random_bool(PLAIN),
            (denial, plain) if denial || plain => denial,
            _ => continue,
        };
        let left = open_cases(world, sources, questions, (i, denial));
        let drawn = left.choose_weighted(&mut rng, |(case, _)| case.odds()).ok();
        let Some((_, pairs)) = drawn.filter(|_| taken) else {
            continue;
        };
        let pair = pairs.choose(&mut rng).expect("an open case has a pair");
        let made = match denial {
            true => turned(world, sources, pair.denial, wording, &mut rng),
            false => plain(world, sources, pair.plain, wording, &mut rng),
        };
        questions[i] = Question {
            id: questions[i].id.clone(),
            ..made
        };
    }
}

/// Whether `q` may be turned: one hop, out of a trap.
fn turns(q: &Question) -> bool {
    q.shape == Primitive::Retrieve && q.trap.is_none()
}

/// The source stating `fact`, if any.
fn stating<'a>(sources: &'a [Source], fact: &Fact) -> Option<&'a Source> {
    sources.iter().find(|s| s.facts.contains(&fact.id))
}

/// What the world's questions rest on, but for question `skip`.
fn used(questions: &[Question], skip: Option<usize>) -> BTreeSet<&str> {
    let others = questions.iter().enumerate();
    let kept = others.filter(|(j, _)| Some(*j) != skip);
    kept.flat_map(|(_, q)| q.support.iter().map(String::as_str))
        .collect()
}

/// The cases of a kind question `i` can be turned into, each with the
/// pairs that make it and rest on nothing another question rests on.
fn open_cases<'a>(
    world: &'a World,
    sources: &[Source],
    questions: &[Question],
    (i, denial): (usize, bool),
) -> Vec<(Case, Vec<Pair<'a>>)> {
    let used = used(questions, Some(i));
    let cases = Case::of(questions[i].answerable(), denial).iter();
    let with = cases.map(|case| (*case, candidates(world, sources, *case, &used)));
    with.filter(|(_, pairs)| !pairs.is_empty()).collect()
}

/// The plain question about `link`, in its split's wording: answered by
/// the source stating it, or missing it when no source does.
fn plain(
    world: &World,
    sources: &[Source],
    link: &Fact,
    wording: Wording,
    rng: &mut ChaCha8Rng,
) -> Question {
    let subject = name(world, &link.subj);
    let written = templates::question(link.pred, &templates::named(subject), wording, rng);
    let facts = vec![link.id.clone()];
    match stating(sources, link) {
        Some(source) => {
            let (answer, cited) = (render(world, &link.obj), vec![source.id.clone()]);
            Question::answerable_with(written, Primitive::Retrieve, 1, answer, facts, cited)
        }
        None => {
            let missing = format!(
                "no source mentions {}",
                templates::describe(link.pred, subject)
            );
            let absent = link.id.clone();
            Question::unanswerable(written, Primitive::Retrieve, 1, missing, absent, facts)
        }
    }
}

/// The question about `denial`, as the split words it.
fn written(world: &World, denial: &Fact, wording: Wording, rng: &mut ChaCha8Rng) -> Written {
    let forms = questions(denial.pred).expect("only a link is denied");
    let seen = *forms.seen.choose(rng).expect("questions are non-empty");
    let form = match wording {
        Wording::Seen => seen,
        Wording::ValHeld => forms.val_held,
        Wording::OodHeld => forms.held_out,
    };
    templates::asked(form, &templates::named(name(world, &denial.subj)))
}

/// `written` as a question: answered by the source stating `denial`, or
/// missing it when no source does.
fn turned(
    world: &World,
    sources: &[Source],
    denial: &Fact,
    wording: Wording,
    rng: &mut ChaCha8Rng,
) -> Question {
    let written = written(world, denial, wording, rng);
    let facts = vec![denial.id.clone()];
    match stating(sources, denial) {
        Some(source) => Question::answerable_with(
            written,
            Primitive::Retrieve,
            1,
            render(world, &denial.obj),
            facts,
            vec![source.id.clone()],
        ),
        None => {
            let link = templates::describe(denial.pred, name(world, &denial.subj));
            let missing = format!("what is denied to be {link}");
            let absent = denial.id.clone();
            Question::unanswerable(written, Primitive::Retrieve, 1, missing, absent, facts)
        }
    }
}
