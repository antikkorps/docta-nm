//! The questions asking a world's negated facts (docs/design-negation.md):
//! "Which guild is Orlan Teste not a member of?"
//!
//! A one-hop question out of a trap is turned, at the weight's odds, into a
//! question about a negated fact: one a source states if the question had
//! an answer, one kept out of every source if it had none. So a world keeps
//! its nine questions, and as many go unanswered, shape by shape. A negated
//! fact is asked once at most, and never where a false claim is made about
//! its subject and relation.
//!
//! Only a subject with two negated facts is asked, one stated and one kept
//! out: with or without an answer, the sources deny one thing of it, so a
//! subject nothing is denied of never says "no answer" by itself, and the
//! relation has to be read. That is a person; a guild has one link.
//!
//! The answer is the value the sources deny: a subject is linked to one
//! entity and so not to several, but one only is written as denied.
//!
//! On a stream of its own, before the questions' forms
//! (crate::question_forms), which a negated question takes like any other;
//! 0 asks none.

use crate::corpus::{Primitive, Question, Source};
use crate::model::{Fact, World};
use crate::negated_clauses::questions;
use crate::sources::{name, render};
use crate::split::Wording;
use crate::templates::{self, Written};
use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use std::collections::BTreeSet;

/// After the negated sentences' own (crate::negated_sentences).
const STREAM: u64 = 13;

/// Turns a share `weight` of the one-hop questions out of a trap into
/// questions about a negated fact, where the world has one left to ask.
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
    let mut asked = BTreeSet::new();
    for q in questions.iter_mut().filter(|q| turns(q)) {
        // Drawn for every such question, whether a denial is left or not.
        let taken = rng.random_bool(weight);
        let left = candidates(world, sources, q.answerable(), &asked);
        let Some(denial) = left.choose(&mut rng).copied().filter(|_| taken) else {
            continue;
        };
        asked.insert(denial.id.clone());
        let written = written(world, denial, wording, &mut rng);
        *q = Question {
            id: q.id.clone(),
            ..turned(world, sources, denial, written)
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

/// The negated facts a question may still ask: stated or not as `stated`
/// says, their subject's other negated fact the other way, not asked yet,
/// and under no trap.
fn candidates<'a>(
    world: &'a World,
    sources: &[Source],
    stated: bool,
    asked: &BTreeSet<String>,
) -> Vec<&'a Fact> {
    let trapped = |d: &Fact| {
        let claims = sources.iter().flat_map(|s| &s.false_claims);
        let same = |f: &Fact| f.subj == d.subj && f.pred == d.pred;
        claims
            .into_iter()
            .any(|(id, _)| world.fact(id).is_some_and(same))
    };
    let is_stated = |d: &Fact| stating(sources, d).is_some();
    let paired = |d: &Fact| {
        let other = |f: &&Fact| f.negated && f.subj == d.subj && f.id != d.id;
        let others: Vec<&Fact> = world.facts.iter().filter(other).collect();
        others.len() == 1 && is_stated(others[0]) != stated
    };
    let free =
        |d: &&Fact| d.negated && !asked.contains(&d.id) && is_stated(d) == stated && paired(d);
    let left = world.facts.iter().filter(free);
    left.filter(|d| !trapped(d)).collect()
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
fn turned(world: &World, sources: &[Source], denial: &Fact, written: Written) -> Question {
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
