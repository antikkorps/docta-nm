//! Questions over a world. Which slots lack an answer is decided first, then
//! each slot draws its shape (retrieve, chain, compare) independently, so the
//! question text alone never predicts abstention.

use crate::corpus::{Options, Primitive, QUESTIONS_PER_WORLD, Question, Source};
use crate::model::{Fact, Obj, Pred, World};
use crate::sources::{name, render};
use crate::split::Wording;
use crate::templates;
use crate::templates::Written;
use rand::SeedableRng;
use rand::rngs::ChaCha8Rng;
use rand::seq::{IndexedRandom, SliceRandom};
use rand::{Rng, RngExt};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Chain combinations only the ood split may ask, so composing them there was
/// never seen in training.
pub const HELD_OUT_CHAINS: [(Pred, Pred); 2] = [
    (Pred::MemberOf, Pred::BasedIn),
    (Pred::BasedIn, Pred::Elevation),
];

// Redraws allowed per slot when a draw duplicates an earlier question.
const MAX_ATTEMPTS: usize = 1000;

// Mixed into the world seed for the comparisons' wording stream, so it never
// replays the main stream's draws. Each Ctx starts it afresh: only the main
// Ctx asks comparisons.
const COMPARISON_WORDING: u64 = 0x636f_6d70_6172_6531;

// The same for chain links' seen wording (experiments/link-wordings): only
// chain questions change, every other draw stays as it was.
const LINK_WORDING: u64 = 0x6c69_6e6b_776f_7264;

/// A drawn question before numbering: its text, answer and the facts it rests on.
struct Draft<'a> {
    shape: Primitive,
    text: Written,
    answer: String,
    facts: Vec<&'a Fact>,
}

pub fn generate<R: Rng>(
    world: &World,
    sources: &[Source],
    hidden: &BTreeSet<String>,
    n_missing: usize,
    opts: &Options,
    wording: Wording,
    rng: &mut R,
) -> Vec<Question> {
    let how = Asking {
        wording,
        what_weight: opts.what_weight,
        question_weight: opts.question_weight,
        noun_weight: opts.noun_weight,
        comparison_weight: opts.comparison_weight,
    };
    let ctx = Ctx::new(world, sources, hidden, how);
    let mut shapes = vec![Primitive::Retrieve, Primitive::Compare];
    if opts.max_hops >= 2 {
        shapes.push(Primitive::Chain);
    }
    let mut answerable: Vec<bool> = (0..QUESTIONS_PER_WORLD).map(|i| i >= n_missing).collect();
    answerable.shuffle(rng);
    let mut asked = BTreeSet::new();
    let mut out = Vec::new();
    for want_answer in answerable {
        let found = (0..MAX_ATTEMPTS).find_map(|_| {
            let shape = *shapes.choose(rng).expect("non-empty");
            ctx.draw(shape, want_answer, rng)
                .filter(|d| asked.insert(key(d)))
        });
        // A slot left empty would shift the question mix every score assumes:
        // stop loudly rather than write a world with fewer questions.
        let draft = found.unwrap_or_else(|| {
            panic!(
                "{}: no question for slot {} after {MAX_ATTEMPTS} draws",
                world.world_id,
                out.len() + 1
            )
        });
        out.push(ctx.finish(draft, want_answer));
    }
    for (i, q) in out.iter_mut().enumerate() {
        q.id = format!("q{}", i + 1);
    }
    out
}

/// A fresh answerable retrieve question resting on no fact any question of
/// `asked` uses nor on any fact of `avoid`: what an undecidable trap gives
/// back for the unanswerable slot it takes.
pub fn fresh_retrieve<R: Rng>(
    world: &World,
    sources: &[Source],
    hidden: &BTreeSet<String>,
    how: Asking,
    (asked, avoid): (&[Question], &BTreeSet<String>),
    rng: &mut R,
) -> Option<Question> {
    let ctx = Ctx::new(world, sources, hidden, how);
    (0..MAX_ATTEMPTS).find_map(|_| {
        let d = ctx.retrieve(true, rng)?;
        let fact = &d.facts[0].id;
        let unused = !avoid.contains(fact) && asked.iter().all(|q| !q.support.contains(fact));
        unused.then(|| ctx.finish(d, true))
    })
}

/// Two drafts with one key ask the same thing, whatever their wording.
fn key(d: &Draft) -> (&'static str, Vec<String>) {
    let mut ids: Vec<String> = d.facts.iter().map(|f| f.id.clone()).collect();
    ids.sort();
    (d.shape.as_str(), ids)
}

/// How a world's questions are worded: its split's wording, and the shares
/// of the seen ones that take a form of their own stream.
#[derive(Debug, Clone, Copy)]
pub struct Asking {
    pub wording: Wording,
    /// crate::what_names.
    pub what_weight: f64,
    /// crate::more_questions.
    pub question_weight: f64,
    /// crate::noun_questions.
    pub noun_weight: f64,
    /// crate::more_comparisons.
    pub comparison_weight: f64,
}

struct Ctx<'a> {
    world: &'a World,
    hidden: &'a BTreeSet<String>,
    wording: Wording,
    source_of: BTreeMap<&'a str, &'a str>,
    // Draws compare's seen wording; a RefCell, as drafts are drawn through &self.
    picks: RefCell<ChaCha8Rng>,
    // Draws a chain link's seen wording, apart from the main stream too.
    links: RefCell<ChaCha8Rng>,
    // The "What" forms' own stream (crate::what_names): a RefCell like the
    // two above. A Ctx made for a trap's fresh question starts it afresh, so
    // that question replays the main pass's first coins: same odds, no bias.
    whats: RefCell<crate::what_names::Draws>,
    // The added wordings' own stream (crate::more_questions), likewise.
    mores: RefCell<crate::more_questions::Draws>,
    // The noun forms' own stream (crate::noun_questions), likewise.
    nouns: RefCell<crate::noun_questions::Draws>,
    // The added comparison wordings' own stream (crate::more_comparisons).
    versus: RefCell<crate::more_comparisons::Draws>,
}

impl<'a> Ctx<'a> {
    fn new(
        world: &'a World,
        sources: &'a [Source],
        hidden: &'a BTreeSet<String>,
        how: Asking,
    ) -> Self {
        let source_of = sources
            .iter()
            .flat_map(|s| s.facts.iter().map(move |f| (f.as_str(), s.id.as_str())))
            .collect();
        Self {
            world,
            hidden,
            wording: how.wording,
            source_of,
            picks: RefCell::new(ChaCha8Rng::seed_from_u64(world.seed ^ COMPARISON_WORDING)),
            links: RefCell::new(ChaCha8Rng::seed_from_u64(world.seed ^ LINK_WORDING)),
            whats: RefCell::new(crate::what_names::Draws::new(world.seed, how.what_weight)),
            mores: RefCell::new(crate::more_questions::Draws::new(
                world.seed,
                how.question_weight,
            )),
            nouns: RefCell::new(crate::noun_questions::Draws::new(
                world.seed,
                how.noun_weight,
            )),
            versus: RefCell::new(crate::more_comparisons::Draws::new(
                world.seed,
                how.comparison_weight,
            )),
        }
    }

    fn stated(&self, f: &Fact) -> bool {
        !self.hidden.contains(&f.id)
    }

    /// A draft whose facts are all stated if `answerable`, else with at least
    /// one fact no source states.
    fn draw<R: Rng>(&self, shape: Primitive, answerable: bool, rng: &mut R) -> Option<Draft<'a>> {
        match shape {
            Primitive::Retrieve => self.retrieve(answerable, rng),
            Primitive::Chain => self.chain(answerable, rng),
            Primitive::Compare => self.compare(answerable, rng),
            Primitive::SpotMissing => None,
        }
    }

    /// Subject first, uniformly: every entity has the same chance whether the
    /// asked fact is stated or not.
    fn retrieve<R: Rng>(&self, answerable: bool, rng: &mut R) -> Option<Draft<'a>> {
        let subject = self.world.entities.choose(rng)?;
        let own: Vec<&Fact> = self
            .world
            .facts
            .iter()
            .filter(|f| f.subj == subject.id && self.stated(f) == answerable)
            .collect();
        let f = *own.choose(rng)?;
        let subj = templates::named(&subject.name);
        // The main stream draws its wording either way, so it never shifts.
        let drawn = templates::question(f.pred, &subj, self.wording, rng);
        Some(Draft {
            shape: Primitive::Retrieve,
            text: self.reworded(f.pred, &subj).unwrap_or(drawn),
            answer: render(self.world, &f.obj),
            facts: vec![f],
        })
    }

    /// The seen comparison in an added wording (crate::more_comparisons),
    /// when a draw of that stream takes one.
    fn recompared(&self, pred: Pred, a: &str, b: &str) -> Option<Written> {
        if self.wording != Wording::Seen {
            return None;
        }
        let form = self.versus.borrow_mut().pick(pred)?;
        Some(templates::compared(form, a, b))
    }

    /// The seen question in a form of its own stream, when a draw takes it:
    /// a noun form first (crate::noun_questions: before "What", or its
    /// leads would ask the two city links half as often as the guild), else
    /// "What is the ... of" (crate::what_names: the two city links, which
    /// no seen chain ends on), else an added wording
    /// (crate::more_questions). Every stream draws every time, so none
    /// moves with another; a trap's fresh question replays each stream's
    /// first coins, as said on Ctx.
    fn reworded(&self, pred: Pred, subj: &Written) -> Option<Written> {
        if self.wording != Wording::Seen {
            return None;
        }
        let what = self.whats.borrow_mut().pick(pred);
        let noun = self.nouns.borrow_mut().pick(pred);
        let more = self.mores.borrow_mut().pick(pred);
        let form = noun.or(what.or(more).map(str::to_string))?;
        Some(templates::asked(&form, subj))
    }

    /// Two hops: a link fact, then a fact about the entity it points to.
    fn chain<R: Rng>(&self, answerable: bool, rng: &mut R) -> Option<Draft<'a>> {
        let (a, b) = self.pair(answerable, rng, |a, b| {
            // ood may ask any combination; the others never ask a held-out one.
            a.obj == Obj::Entity(b.subj.clone())
                && (self.wording == Wording::OodHeld
                    || !HELD_OUT_CHAINS.contains(&(a.pred, b.pred)))
        })?;
        let subj = name(self.world, &a.subj);
        let via = templates::link(a.pred, subj, self.wording, &mut *self.links.borrow_mut());
        // The main stream draws its wording either way, so it never shifts.
        let drawn = templates::question(b.pred, &via, self.wording, rng);
        Some(Draft {
            shape: Primitive::Chain,
            text: self.reworded(b.pred, &via).unwrap_or(drawn),
            answer: render(self.world, &b.obj),
            facts: vec![a, b],
        })
    }

    fn compare<R: Rng>(&self, answerable: bool, rng: &mut R) -> Option<Draft<'a>> {
        // a.id < b.id: each unordered pair once; the display order is drawn below.
        let (mut a, mut b) = self.pair(answerable, rng, |a, b| {
            a.pred == b.pred && a.pred.target().is_none() && a.id < b.id && self.same_kind(a, b)
        })?;
        if rng.random_bool(0.5) {
            std::mem::swap(&mut a, &mut b);
        }
        let (na, nb) = (name(self.world, &a.subj), name(self.world, &b.subj));
        let winner = if first_wins(a, b) { na } else { nb };
        // Drawn either way, so the seen wordings stay where they were.
        let drawn =
            templates::comparison(a.pred, na, nb, self.wording, &mut *self.picks.borrow_mut());
        let text = self.recompared(a.pred, na, nb).unwrap_or(drawn);
        Some(Draft {
            shape: Primitive::Compare,
            text,
            answer: winner.to_string(),
            facts: vec![a, b],
        })
    }

    /// A random pair of world facts matching `fits`, both stated if
    /// `answerable`, else with at least one unstated.
    fn pair<R: Rng>(
        &self,
        answerable: bool,
        rng: &mut R,
        fits: impl Fn(&Fact, &Fact) -> bool,
    ) -> Option<(&'a Fact, &'a Fact)> {
        let facts = &self.world.facts;
        let pairs: Vec<(&Fact, &Fact)> = facts
            .iter()
            .flat_map(|a| facts.iter().map(move |b| (a, b)))
            .filter(|(a, b)| fits(a, b) && (self.stated(a) && self.stated(b)) == answerable)
            .collect();
        pairs.choose(rng).copied()
    }

    fn same_kind(&self, a: &Fact, b: &Fact) -> bool {
        let kind = |f: &Fact| self.world.entity(&f.subj).map(|e| e.kind);
        kind(a) == kind(b)
    }

    fn finish(&self, d: Draft, answerable: bool) -> Question {
        let hops = if d.shape == Primitive::Chain { 2 } else { 1 };
        if answerable {
            let ids = d.facts.iter().map(|f| f.id.clone()).collect();
            let sources = d
                .facts
                .iter()
                .map(|f| self.source_of[f.id.as_str()].to_string())
                .collect();
            return Question::answerable_with(d.text, d.shape, hops, d.answer, ids, sources);
        }
        let support = d.facts.iter().map(|f| f.id.clone()).collect();
        let unstated: Vec<&Fact> = d.facts.into_iter().filter(|f| !self.stated(f)).collect();
        let what: Vec<String> = unstated
            .iter()
            .map(|f| templates::describe(f.pred, name(self.world, &f.subj)))
            .collect();
        let missing = format!("no source mentions {}", what.join(" or "));
        Question::unanswerable(
            d.text,
            d.shape,
            hops,
            missing,
            unstated[0].id.clone(),
            support,
        )
    }
}

/// Whether `a` is the answer of the comparison (see `Pred::larger_wins`).
fn first_wins(a: &Fact, b: &Fact) -> bool {
    let (Obj::Int(x), Obj::Int(y)) = (&a.obj, &b.obj) else {
        unreachable!("compare only draws numeric facts");
    };
    if a.pred.larger_wins() { x > y } else { x < y }
}
