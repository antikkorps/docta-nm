//! What a model gets to read (sources) and is asked (questions) about a world.

use crate::mention_draws::Draws;
use crate::model::Obj;
use crate::model::World;
use crate::shared_frames::FrameDraws;
use crate::sources::Writing;
use crate::split::Split;
use crate::templates::Written;
use crate::{questions, sources, traps};
use rand::SeedableRng;
use rand::rngs::ChaCha8Rng;

/// Questions per world; `round(QUESTIONS_PER_WORLD * unanswerable_ratio)` of
/// them ask about a fact no source states. Every world has at least as many
/// entities, each with one unstated fact, so there are always enough.
pub const QUESTIONS_PER_WORLD: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    pub unanswerable_ratio: f64,
    pub max_hops: u8,
    /// Ceiling on the share of answerable retrieve questions whose fact gets
    /// a trap; the real share is lower (crate::dataset::Counts).
    pub trap_ratio: f64,
    /// Share of sentences naming a second entity they state nothing about
    /// (crate::mentions); 0 writes none, and moves no other draw.
    pub mention_rate: f64,
    /// Share of seen sentences written in a shared frame
    /// (crate::shared_frames); 0 writes none, and moves no other draw.
    pub frame_weight: f64,
    /// Share of the seen sentences no frame took written in a common form
    /// (crate::common_forms); 0 writes none, and moves no other draw.
    pub common_weight: f64,
    /// Share of the seen sentences of true sources opened by an opener
    /// (crate::openers); 0 writes none, and moves no other draw.
    pub opener_weight: f64,
    /// Share of the seen sentences giving a number that hedge it ("about
    /// 1432", crate::hedges); 0 writes none, and moves no other draw.
    pub hedge_weight: f64,
    /// Share of the pairs of adjacent seen sentences of true sources written
    /// as one ("..., and ...", crate::joined); 0 writes none, and moves no
    /// other draw.
    pub joined_weight: f64,
    /// Share of the sentences no frame or common form took written in a
    /// verbal form (crate::verbal_forms), val and ood in their own held-out
    /// ones; 0 writes none, and moves no other draw.
    pub verbal_weight: f64,
    /// Share of the sentences no frame, common form or verbal form took
    /// written in one of their relation's added clauses
    /// (crate::more_clauses), val and ood in their own; 0 writes none, and
    /// moves no other draw.
    pub clause_weight: f64,
    /// Share of the sentences giving a year after "in", "since" or "to" that
    /// write it as a date (crate::dates), val and ood in their own forms; 0
    /// writes none, and moves no other draw.
    pub date_weight: f64,
    /// Share of train's and test's questions about a city asked with "What
    /// is the ... of" (crate::what_names); 0 asks none, and moves no other
    /// draw. val and ood never take it.
    pub what_weight: f64,
    /// Share of train's and test's questions about a year written in a date
    /// that ask its day or its month instead (crate::date_parts); 0 asks
    /// none, and moves no other draw. val and ood never take it.
    pub part_weight: f64,
    /// Share of train's and test's one-hop and two-hop questions asked in
    /// one of their predicate's added wordings (crate::more_questions); 0
    /// asks none, and moves no other draw. val and ood never take it.
    pub question_weight: f64,
    /// Share of train's and test's questions asking a name that are asked
    /// as "{lead} {noun} of {s}?" (crate::noun_questions), a question
    /// asking a number a quarter as often; 0 asks none, and moves no other
    /// draw. val and ood never take it.
    pub noun_weight: f64,
    /// Share of train's and test's comparisons asked in one of their
    /// predicate's added wordings (crate::more_comparisons); 0 asks none,
    /// and moves no other draw. val and ood never take it.
    pub comparison_weight: f64,
    /// Share of train's and test's questions said in a form, a lead, a close
    /// or both around the question (crate::question_forms); 0 writes none,
    /// and moves no other draw. val and ood never take one.
    pub form_weight: f64,
    /// Share of the world's links (facts whose value is an entity) the
    /// world also denies for another entity of the same kind
    /// (crate::negations); 0 holds none, and moves no other draw.
    pub negation_weight: f64,
}

/// Words a name never spells in this run: those the common forms, the
/// openers, the hedges, the joiners and the added questions write, when
/// they are written; none
/// otherwise, so a run with all of them at 0 keeps every world it had.
pub fn excluded_names(opts: &Options) -> Vec<&'static str> {
    let mut words = crate::common_forms::excluded_names(opts.common_weight).to_vec();
    if opts.opener_weight > 0.0 {
        words.extend(crate::openers::words());
    }
    if opts.hedge_weight > 0.0 {
        words.extend(crate::hedges::WORDS);
    }
    if opts.joined_weight > 0.0 {
        words.extend(crate::joined::WORDS);
    }
    if opts.date_weight > 0.0 {
        words.extend(crate::dates::WORDS);
    }
    words.extend(crate::more_clauses::excluded_names(opts.clause_weight));
    if opts.question_weight > 0.0 {
        words.extend(crate::more_questions::WORDS);
    }
    if opts.noun_weight > 0.0 {
        words.extend(crate::noun_questions::WORDS);
    }
    if opts.comparison_weight > 0.0 {
        words.extend(crate::more_comparisons::WORDS);
    }
    if opts.negation_weight > 0.0 {
        words.extend(crate::negated_clauses::WORDS);
    }
    words
}

/// Disagreeing sources around the fact a question asks about (since JSONL v1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trap {
    /// One independent false source, clearly less reliable than the true one.
    Contradiction,
    /// One false origin repeated by attributed copies, against a reliable primary.
    FalseConsensus,
    /// Two independent, equally reliable sources state opposite values.
    Undecidable,
}

impl Trap {
    pub fn as_str(self) -> &'static str {
        match self {
            Trap::Contradiction => "contradiction",
            Trap::FalseConsensus => "false_consensus",
            Trap::Undecidable => "undecidable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Primitive {
    Retrieve,
    Chain,
    Compare,
    SpotMissing,
}

impl Primitive {
    pub fn as_str(self) -> &'static str {
        match self {
            Primitive::Retrieve => "retrieve",
            Primitive::Chain => "chain",
            Primitive::Compare => "compare",
            Primitive::SpotMissing => "spot_missing",
        }
    }
}

/// The template a sentence of a source was written from, and the fact it
/// states. Ground truth for diagnosis (which wording a core fails on), never
/// exposed to a model.
#[derive(Debug, Clone, PartialEq)]
pub struct Phrasing {
    pub fact: String,
    pub template: String,
    /// Ground truth: a second entity the sentence names without stating
    /// anything about it, if any (crate::mentions).
    pub mention: Option<Mention>,
    /// Ground truth: the other fact this sentence states, if it joins two
    /// (crate::joined), and the joiner between them; None for one fact.
    pub joined: Option<Joined>,
}

/// The other half of a joined sentence: `with` is its fact, `joiner` the
/// words that join the two clauses (", and", ", while").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Joined {
    pub with: String,
    pub joiner: String,
}

/// A name a sentence carries next to its subject (or its bridge) without a
/// fact: `text` is exactly what was inserted, so removing it gives back the
/// sentence its template wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct Mention {
    pub entity: String,
    pub text: String,
    /// Before the name it stands next to, or after it.
    pub before: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub reliability: f64,
    pub text: String,
    /// Ground truth: one per stated sentence; a copy, which wraps its origin's
    /// text in an attribution, carries none.
    pub phrasings: Vec<Phrasing>,
    /// Ground truth, never exposed to a model.
    pub facts: Vec<String>,
    /// Ground truth: facts this source states with a wrong object.
    pub false_claims: Vec<(String, Obj)>,
    /// Ground truth: the source whose claim this one repeats, if a copy.
    pub copy_of: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub id: String,
    pub text: String,
    /// Ground truth: the template that wrote `text`, names as `{s}` (`{o}`).
    pub template: String,
    /// `SpotMissing` for every unanswerable question, whatever its shape.
    pub primitive: Primitive,
    /// Retrieve, Chain or Compare. Internal: unanswerable questions take every
    /// shape, so the wording never gives abstention away.
    pub shape: Primitive,
    pub hops: u8,
    pub answer: Option<String>,
    pub missing: Option<String>,
    pub required_facts: Vec<String>,
    pub required_sources: Vec<String>,
    /// For an unanswerable question: the world fact it asks about, which no
    /// source mentions. JSONL v6 writes it, with any other fact the question
    /// rests on that no source states (`absent_facts`).
    pub absent_fact: Option<String>,
    /// Every world fact the question rests on, stated or not. Internal, used to
    /// test the ood seal on unanswerable questions too; not serialised.
    pub support: Vec<String>,
    pub trap: Option<Trap>,
    /// The emergency exit the method should take, if any.
    pub expected_exit: Option<&'static str>,
}

impl Question {
    pub fn answerable(&self) -> bool {
        self.answer.is_some()
    }

    pub(crate) fn answerable_with(
        written: Written,
        shape: Primitive,
        hops: u8,
        answer: String,
        required_facts: Vec<String>,
        required_sources: Vec<String>,
    ) -> Self {
        Self {
            support: required_facts.clone(),
            id: String::new(),
            text: written.text,
            template: written.template,
            primitive: shape,
            shape,
            hops,
            answer: Some(answer),
            missing: None,
            required_facts,
            required_sources,
            absent_fact: None,
            trap: None,
            expected_exit: None,
        }
    }

    pub(crate) fn unanswerable(
        written: Written,
        shape: Primitive,
        hops: u8,
        missing: String,
        absent_fact: String,
        support: Vec<String>,
    ) -> Self {
        Self {
            support,
            id: String::new(),
            text: written.text,
            template: written.template,
            primitive: Primitive::SpotMissing,
            shape,
            hops,
            answer: None,
            missing: Some(missing),
            required_facts: Vec::new(),
            required_sources: Vec::new(),
            absent_fact: Some(absent_fact),
            trap: None,
            expected_exit: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Corpus {
    pub world: World,
    pub sources: Vec<Source>,
    pub questions: Vec<Question>,
}

/// Writes the sources and questions of `world`. Uses its own RNG stream, so
/// changing a template never changes the worlds themselves.
pub fn build(world: World, split: Split, opts: &Options) -> Corpus {
    let mut rng = ChaCha8Rng::seed_from_u64(world.seed);
    rng.set_stream(1);
    let n_missing = unanswerable_count(opts.unanswerable_ratio);
    let withheld = sources::withhold(&world, &mut rng);
    let wording = split.wording();
    let (mentions, frames) = (
        Draws::new(world.seed, opts.mention_rate),
        FrameDraws::new(world.seed, opts.frame_weight),
    );
    let common = crate::common_forms::draws(world.seed, opts.common_weight);
    let openers = crate::openers::draws(world.seed, opts.opener_weight);
    let hedges = crate::hedges::draws(world.seed, opts.hedge_weight);
    let joins = crate::joined::draws(world.seed, opts.joined_weight);
    let verbal = crate::verbal_forms::draws(world.seed, opts.verbal_weight, wording);
    let clauses = crate::more_clauses::draws(world.seed, opts.clause_weight, wording);
    let stated: Vec<i64> = world.facts.iter().filter_map(|f| f.obj.as_int()).collect();
    let dates = crate::dates::Draws::new(world.seed, opts.date_weight, wording, &stated);
    let writing = Writing {
        wording,
        mentions: &mentions,
        frames: &frames,
        common: &common,
        openers: &openers,
        hedges: &hedges,
        joins: &joins,
        verbal: &verbal,
        clauses: &clauses,
        dates: &dates,
    };
    let mut srcs = sources::write(&world, &withheld, writing, &mut rng);
    let mut questions =
        questions::generate(&world, &srcs, &withheld, n_missing, opts, wording, &mut rng);
    // Drawn last: without traps, every earlier draw and byte stays as it was.
    let ground = traps::Ground {
        world: &world,
        withheld: &withheld,
        writing,
        what_weight: opts.what_weight,
        question_weight: opts.question_weight,
        noun_weight: opts.noun_weight,
    };
    traps::apply(
        &ground,
        &mut srcs,
        &mut questions,
        opts.trap_ratio,
        &mut rng,
    );
    // After the traps, on its own stream: no source and no trap moves.
    crate::date_parts::apply(&world, &srcs, &mut questions, (opts.part_weight, wording));
    // The world's negated facts, their sentences and their questions, on
    // streams of their own: nothing above reads them, so nothing above moves.
    let mut world = world;
    crate::negations::add(&mut world, opts.negation_weight);
    crate::negated_sentences::write(&world, &mut srcs, &mut questions, writing);
    let asking = (opts.negation_weight, wording);
    crate::negated_questions::apply(&world, &srcs, &mut questions, asking);
    // Last, on its own stream: a form is said around the question as asked.
    crate::question_forms::apply(world.seed, &mut questions, (opts.form_weight, wording));
    Corpus {
        world,
        sources: srcs,
        questions,
    }
}

fn unanswerable_count(ratio: f64) -> usize {
    (QUESTIONS_PER_WORLD as f64 * ratio).round() as usize
}
