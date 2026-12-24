//! The Read core in the engine against `reader.py`: the scores, what is
//! copied at every body word, and the answer, for both pointers
//! (`experiments/rust-read/fixture.py` wrote the fixture).

use docta_engine::{Core, Excerpt, Pointed};
use serde::Deserialize;

const CORE: &[u8] = include_bytes!("fixtures/read.core");
const CASES: &str = include_str!("fixtures/read.jsonl");

#[derive(Deserialize)]
struct Text {
    source_id: String,
    title: String,
    body: String,
}

#[derive(Deserialize)]
struct Case {
    question: String,
    excerpts: Vec<Text>,
    bridge: bool,
    answer: Option<(String, String)>,
    scores: Vec<f32>,
    copies: Vec<(usize, String, String)>,
}

fn cases() -> Vec<Case> {
    CASES
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn excerpts(case: &Case) -> Vec<Excerpt<'_>> {
    let mut out = Vec::new();
    for t in &case.excerpts {
        out.push(Excerpt {
            id: &t.source_id,
            title: &t.title,
            body: &t.body,
        });
    }
    out
}

#[test]
fn each_token_gets_pytorch_s_score_from_each_pointer() {
    let core = Core::read(CORE).unwrap();
    for case in cases() {
        let ids = core.tokens(&case.question, &excerpts(&case));
        let got = core.scores(&ids, case.bridge).unwrap();
        assert_eq!(got.len(), case.scores.len(), "{:?}", case.question);
        for (ours, theirs) in got.iter().zip(&case.scores) {
            assert!(
                (ours - theirs).abs() < 1e-5,
                "{:?}: {ours} for {theirs}",
                case.question
            );
        }
    }
}

#[test]
fn every_body_word_copies_what_python_copies_there() {
    let core = Core::read(CORE).unwrap();
    let mut names = 0;
    for case in cases() {
        let got = core.copies(&case.question, &excerpts(&case));
        assert_eq!(got, case.copies, "{:?}", case.question);
        names += got.iter().filter(|(_, text, _)| text.contains(' ')).count();
    }
    // Names of several words are among them ("Orlan Teste").
    assert!(names > 0);
}

#[test]
fn the_answer_is_python_s_with_its_source_or_nothing() {
    let core = Core::read(CORE).unwrap();
    let (mut some, mut none) = (0, 0);
    for case in cases() {
        let got = core
            .point(&case.question, &excerpts(&case), case.bridge)
            .unwrap();
        let expected = case.answer.map(|(text, source)| Pointed { text, source });
        assert_eq!(got, expected, "{:?} bridge {}", case.question, case.bridge);
        if got.is_some() { some += 1 } else { none += 1 }
    }
    assert!(some > 0 && none > 0);
}

#[test]
fn a_core_answers_only_what_its_kind_answers() {
    let read = Core::read(CORE).unwrap();
    let why = read.logit(&[1, 9]).unwrap_err().to_string();
    assert!(why.contains("a Read core points at a word"), "{why}");
    let evaluate = Core::read(include_bytes!("fixtures/tiny.core")).unwrap();
    let why = evaluate.scores(&[1, 9], false).unwrap_err().to_string();
    assert!(why.contains("an Evaluate core judges"), "{why}");
}
