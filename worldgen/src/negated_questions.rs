//! The questions a world's negated facts make (docs/design-negation.md):
//! "Which guild is Orlan Teste not a member of?", and the plain question
//! about a link whose denial the sources state.
//!
//! A one-hop question out of a trap is turned, at the weight's odds, into
//! one of the cases a negated fact makes (crate::polarity_cases): one with
//! an answer if the question had one, one without if it had none. So a
//! world keeps its nine questions, and as many go unanswered, shape by
//! shape. The kind and the case are drawn first, among those the world can
//! still make, then the link that makes it: drawn the other way round, the cases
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
use crate::polarity_cases::{Case, Kind, Pair, open, pairs};
use crate::sources::{name, render};
use crate::split::Wording;
use crate::templates::{self, Written};
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::collections::BTreeSet;

/// After the negated sentences' own (crate::negated_sentences).
const STREAM: u64 = 13;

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
    for i in 0..questions.len() {
        if !turns(&questions[i]) {
            continue;
        }
        // Drawn for every such question, whether a case is left or not.
        let taken = rng.random_bool(weight);
        let drawn = drawn(world, sources, questions, i, &mut rng);
        let Some((kind, pair)) = drawn.filter(|_| taken) else {
            continue;
        };
        let made = match kind.asks_denial() {
            true => turned(world, sources, pair.denial, wording, &mut rng),
            false => plain(world, sources, pair.plain, wording, &mut rng),
        };
        questions[i] = Question {
            id: questions[i].id.clone(),
            ..made
        };
    }
}

/// What question `i` would be turned into: the kind among those the world
/// can still make, the case within the kind, then the pair. All three rest
/// on nothing another question of the world rests on.
fn drawn<'a>(
    world: &'a World,
    sources: &[Source],
    questions: &[Question],
    i: usize,
    rng: &mut ChaCha8Rng,
) -> Option<(Kind, Pair<'a>)> {
    // What every question rests on, this one included. A question without
    // an answer often asks the one link its subject leaves unstated: free
    // to be turned on its own link, it found "neither stated" where a
    // question with an answer found that link taken, and whether the plain
    // fact is stated said something of the answer (72 % against 57 %).
    let all = questions.iter().flat_map(|q| &q.support);
    let used: BTreeSet<&str> = all.map(String::as_str).collect();
    let kinds = open(world, sources, &used);
    let kind = *kinds.choose_weighted(rng, |k| k.odds()).ok()?;
    let cases = kind.cases(questions[i].answerable()).iter();
    let with = cases.map(|c| (*c, pairs(world, sources, (kind, *c), &used)));
    let left: Vec<(Case, Vec<Pair>)> = with.filter(|(_, ps)| !ps.is_empty()).collect();
    let (_, made) = left.choose_weighted(rng, |(case, _)| case.odds()).ok()?;
    Some((kind, *made.choose(rng)?))
}

/// Whether `q` may be turned: one hop, out of a trap.
fn turns(q: &Question) -> bool {
    q.shape == Primitive::Retrieve && q.trap.is_none()
}

/// The source stating `fact`, if any.
fn stating<'a>(sources: &'a [Source], fact: &Fact) -> Option<&'a Source> {
    sources.iter().find(|s| s.facts.contains(&fact.id))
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
