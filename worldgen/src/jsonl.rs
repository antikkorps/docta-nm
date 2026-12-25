//! Serialises worlds, sources and questions as JSONL v6, one record per line:
//! v1 plus the template that wrote each sentence and question (v2), plus the
//! name a sentence may carry without a fact (v3, crate::mentions), plus the
//! other fact a joined sentence states (v4, docs/design-joined-sentences.md),
//! plus whether a fact is a negated one (v5, docs/design-negation.md), plus
//! the facts an unanswerable question misses (v6, same note).
//! Field order is fixed by the record structs, so output is byte-stable.

use crate::corpus::{Corpus, Question, Source};
use crate::model::{Entity, Fact, Obj};
use crate::split::Split;
use serde::Serialize;
use std::collections::BTreeSet;

pub const SCHEMA: &str = "v6";

#[derive(Serialize)]
struct WorldRecord<'a> {
    schema: &'static str,
    r#type: &'static str,
    world_id: &'a str,
    seed: u64,
    split: &'static str,
    entities: Vec<EntityRecord<'a>>,
    facts: Vec<FactRecord<'a>>,
}

#[derive(Serialize)]
struct EntityRecord<'a> {
    id: &'a str,
    kind: &'static str,
    name: &'a str,
}

#[derive(Serialize)]
struct FactRecord<'a> {
    id: &'a str,
    subj: &'a str,
    pred: &'static str,
    obj: ObjValue<'a>,
    negated: bool,
}

/// A fact object is a bare number or an entity id string, as in the brief.
#[derive(Serialize)]
#[serde(untagged)]
enum ObjValue<'a> {
    Int(i64),
    Entity(&'a str),
}

#[derive(Serialize)]
struct SourceRecord<'a> {
    schema: &'static str,
    r#type: &'static str,
    world_id: &'a str,
    source_id: &'a str,
    title: &'a str,
    reliability: f64,
    text: &'a str,
    phrasings: Vec<PhrasingRecord<'a>>,
    facts: &'a [String],
    false_claims: Vec<ClaimRecord<'a>>,
    copy_of: Option<&'a str>,
}

/// The template a sentence was written from, and the name it carries next to
/// its subject or bridge: ground truth, never exposed.
#[derive(Serialize)]
struct PhrasingRecord<'a> {
    fact: &'a str,
    template: &'a str,
    mention: Option<MentionRecord<'a>>,
    joined: Option<JoinedRecord<'a>>,
}

#[derive(Serialize)]
struct JoinedRecord<'a> {
    with: &'a str,
    joiner: &'a str,
}

#[derive(Serialize)]
struct MentionRecord<'a> {
    entity: &'a str,
    text: &'a str,
    before: bool,
}

/// A fact a source states with a wrong object: ground truth, never exposed.
#[derive(Serialize)]
struct ClaimRecord<'a> {
    fact: &'a str,
    obj: ObjValue<'a>,
}

#[derive(Serialize)]
struct QuestionRecord<'a> {
    schema: &'static str,
    r#type: &'static str,
    world_id: &'a str,
    question_id: &'a str,
    text: &'a str,
    template: &'a str,
    primitive: &'static str,
    hops: u8,
    answerable: bool,
    answer: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    missing: Option<&'a str>,
    required_facts: &'a [String],
    required_sources: &'a [String],
    /// The world facts an unanswerable question rests on and no source
    /// states, one or two: ground truth, never exposed. Empty for any other
    /// question.
    absent_facts: Vec<&'a str>,
    trap: Option<&'static str>,
    expected_exit: Option<&'static str>,
}

/// All lines of one world: the world, then its sources, then its questions.
pub fn lines(corpus: &Corpus, split: Split) -> Vec<String> {
    let id = corpus.world.world_id.as_str();
    let mut out = vec![to_line(&world(corpus, split))];
    out.extend(corpus.sources.iter().map(|s| to_line(&source(id, s))));
    let stated: BTreeSet<&str> = corpus
        .sources
        .iter()
        .flat_map(|s| &s.facts)
        .map(|f| f.as_str())
        .collect();
    let asked = corpus.questions.iter();
    out.extend(asked.map(|q| to_line(&question(id, q, &stated))));
    out
}

fn to_line<T: Serialize>(record: &T) -> String {
    serde_json::to_string(record).expect("records always serialise")
}

fn world(c: &Corpus, split: Split) -> WorldRecord<'_> {
    WorldRecord {
        schema: SCHEMA,
        r#type: "world",
        world_id: &c.world.world_id,
        seed: c.world.seed,
        split: split.as_str(),
        entities: c.world.entities.iter().map(entity).collect(),
        facts: c.world.facts.iter().map(fact).collect(),
    }
}

fn entity(e: &Entity) -> EntityRecord<'_> {
    EntityRecord {
        id: &e.id,
        kind: e.kind.as_str(),
        name: &e.name,
    }
}

fn fact(f: &Fact) -> FactRecord<'_> {
    FactRecord {
        id: &f.id,
        subj: &f.subj,
        pred: f.pred.as_str(),
        obj: value(&f.obj),
        negated: f.negated,
    }
}

fn value(obj: &Obj) -> ObjValue<'_> {
    match obj {
        Obj::Int(n) => ObjValue::Int(*n),
        Obj::Entity(id) => ObjValue::Entity(id),
    }
}

fn source<'a>(world_id: &'a str, s: &'a Source) -> SourceRecord<'a> {
    SourceRecord {
        schema: SCHEMA,
        r#type: "source",
        world_id,
        source_id: &s.id,
        title: &s.title,
        reliability: s.reliability,
        text: &s.text,
        phrasings: s
            .phrasings
            .iter()
            .map(|p| PhrasingRecord {
                fact: &p.fact,
                template: &p.template,
                mention: p.mention.as_ref().map(|m| MentionRecord {
                    entity: &m.entity,
                    text: &m.text,
                    before: m.before,
                }),
                joined: p.joined.as_ref().map(|j| JoinedRecord {
                    with: &j.with,
                    joiner: &j.joiner,
                }),
            })
            .collect(),
        facts: &s.facts,
        false_claims: s
            .false_claims
            .iter()
            .map(|(fact, obj)| ClaimRecord {
                fact,
                obj: value(obj),
            })
            .collect(),
        copy_of: s.copy_of.as_deref(),
    }
}

/// What `q` rests on that no source states, when it is unanswerable for
/// that reason: the fact its generator named, and the other one a chain or
/// a comparison may miss too.
fn absent<'a>(q: &'a Question, stated: &BTreeSet<&str>) -> Vec<&'a str> {
    let Some(named) = q.absent_fact.as_deref() else {
        return Vec::new();
    };
    let rest = q.support.iter().map(String::as_str);
    let mut found: Vec<&str> = rest.filter(|f| !stated.contains(f)).collect();
    if !found.contains(&named) {
        found.insert(0, named);
    }
    found
}

fn question<'a>(world_id: &'a str, q: &'a Question, stated: &BTreeSet<&str>) -> QuestionRecord<'a> {
    QuestionRecord {
        schema: SCHEMA,
        r#type: "question",
        world_id,
        question_id: &q.id,
        text: &q.text,
        template: &q.template,
        primitive: q.primitive.as_str(),
        hops: q.hops,
        answerable: q.answerable(),
        answer: q.answer.as_deref(),
        missing: q.missing.as_deref(),
        required_facts: &q.required_facts,
        required_sources: &q.required_sources,
        absent_facts: absent(q, stated),
        trap: q.trap.map(|t| t.as_str()),
        expected_exit: q.expected_exit,
    }
}
