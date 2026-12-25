//! The v6 line format (v5 plus the fact an unanswerable question misses; v5
//! was v4 plus whether a fact is a negated one, false until
//! the negation generator, docs/design-negation.md; v4 was v3 plus the other
//! fact a joined sentence states,
//! with its joiner), checked byte for byte.

use docta_worldgen::corpus::{
    Corpus, Joined, Mention, Phrasing, Primitive, Question, Source, Trap,
};
use docta_worldgen::jsonl::lines;
use docta_worldgen::model::{Entity, Fact, Kind, Obj, Pred, World};
use docta_worldgen::split::Split;

fn tiny() -> Corpus {
    let entity = |id: &str, kind, name: &str| Entity {
        id: id.into(),
        kind,
        name: name.into(),
    };
    let fact = |id: &str, subj: &str, pred, obj| Fact {
        id: id.into(),
        subj: subj.into(),
        pred,
        obj,
        negated: false,
    };
    let question = |answer: Option<&str>, missing: Option<&str>| Question {
        id: "q1".into(),
        text: "In what year was Varnelle founded?".into(),
        template: "In what year was {s} founded?".into(),
        shape: Primitive::Retrieve,
        primitive: if answer.is_some() {
            Primitive::Retrieve
        } else {
            Primitive::SpotMissing
        },
        hops: 1,
        answer: answer.map(Into::into),
        missing: missing.map(Into::into),
        required_facts: answer.map(|_| vec!["f1".into()]).unwrap_or_default(),
        required_sources: answer.map(|_| vec!["s1".into()]).unwrap_or_default(),
        absent_fact: None,
        support: Vec::new(),
        trap: answer.map(|_| Trap::Contradiction),
        expected_exit: None,
    };
    Corpus {
        world: World {
            world_id: "w_000123".into(),
            seed: 123,
            entities: vec![
                entity("e1", Kind::City, "Varnelle"),
                entity("e2", Kind::Person, "Orlan Teste"),
            ],
            facts: vec![
                fact("f1", "e1", Pred::FoundedIn, Obj::Int(1432)),
                fact("f2", "e2", Pred::LivesIn, Obj::Entity("e1".into())),
            ],
        },
        sources: vec![
            Source {
                id: "s1".into(),
                title: "Chronicle of Varnelle".into(),
                reliability: 0.9,
                text: "Varnelle, often confused with Orlan Teste, was founded in 1432.".into(),
                phrasings: vec![Phrasing {
                    fact: "f1".into(),
                    template: "{s} was founded in {o}.".into(),
                    mention: Some(Mention {
                        entity: "e2".into(),
                        text: ", often confused with Orlan Teste,".into(),
                        before: false,
                    }),
                    joined: None,
                }],
                facts: vec!["f1".into()],
                false_claims: Vec::new(),
                copy_of: None,
            },
            Source {
                id: "s2".into(),
                title: "Notes on Varnelle".into(),
                reliability: 0.6,
                text: "According to Annals of Varnelle, Varnelle was founded in 1450.".into(),
                phrasings: Vec::new(),
                facts: Vec::new(),
                false_claims: vec![("f1".into(), Obj::Int(1450))],
                copy_of: Some("s1".into()),
            },
        ],
        questions: vec![
            question(Some("1432"), None),
            question(None, Some("no source mentions it")),
        ],
    }
}

#[test]
fn matches_the_v6_format() {
    let out = lines(&tiny(), Split::Train);
    let expected = [
        r#"{"schema":"v6","type":"world","world_id":"w_000123","seed":123,"split":"train","entities":[{"id":"e1","kind":"city","name":"Varnelle"},{"id":"e2","kind":"person","name":"Orlan Teste"}],"facts":[{"id":"f1","subj":"e1","pred":"founded_in","obj":1432,"negated":false},{"id":"f2","subj":"e2","pred":"lives_in","obj":"e1","negated":false}]}"#,
        r#"{"schema":"v6","type":"source","world_id":"w_000123","source_id":"s1","title":"Chronicle of Varnelle","reliability":0.9,"text":"Varnelle, often confused with Orlan Teste, was founded in 1432.","phrasings":[{"fact":"f1","template":"{s} was founded in {o}.","mention":{"entity":"e2","text":", often confused with Orlan Teste,","before":false},"joined":null}],"facts":["f1"],"false_claims":[],"copy_of":null}"#,
        r#"{"schema":"v6","type":"source","world_id":"w_000123","source_id":"s2","title":"Notes on Varnelle","reliability":0.6,"text":"According to Annals of Varnelle, Varnelle was founded in 1450.","phrasings":[],"facts":[],"false_claims":[{"fact":"f1","obj":1450}],"copy_of":"s1"}"#,
        r#"{"schema":"v6","type":"question","world_id":"w_000123","question_id":"q1","text":"In what year was Varnelle founded?","template":"In what year was {s} founded?","primitive":"retrieve","hops":1,"answerable":true,"answer":"1432","required_facts":["f1"],"required_sources":["s1"],"absent_fact":null,"trap":"contradiction","expected_exit":null}"#,
        r#"{"schema":"v6","type":"question","world_id":"w_000123","question_id":"q1","text":"In what year was Varnelle founded?","template":"In what year was {s} founded?","primitive":"spot_missing","hops":1,"answerable":false,"answer":null,"missing":"no source mentions it","required_facts":[],"required_sources":[],"absent_fact":null,"trap":null,"expected_exit":null}"#,
    ];
    assert_eq!(out, expected);
}

#[test]
fn a_joined_phrasing_names_the_other_fact_and_its_joiner() {
    let mut corpus = tiny();
    corpus.sources[0].phrasings[0].joined = Some(Joined {
        with: "f2".into(),
        joiner: ", and".into(),
    });
    let line = &lines(&corpus, Split::Train)[1];
    assert!(
        line.contains(r#""joined":{"with":"f2","joiner":", and"}"#),
        "{line}"
    );
}

#[test]
fn an_unanswerable_question_names_the_fact_it_misses() {
    let mut corpus = tiny();
    corpus.questions[1].absent_fact = Some("f2".into());
    let line = &lines(&corpus, Split::Train)[4];
    assert!(line.contains(r#""absent_fact":"f2""#), "{line}");
}
