//! The engine's tokens against `words.py`, id by id, on hand-written texts
//! that take every branch (`experiments/rust-forward/token_cases.py`).

use std::collections::BTreeMap;

use docta_engine::{Excerpt, Vocab};
use serde::Deserialize;

const VOCABS: &str = include_str!("fixtures/vocabs.json");
const CASES: &str = include_str!("fixtures/tokens.jsonl");

#[derive(Deserialize)]
struct Told {
    words: Vec<String>,
    name_runs: bool,
}

#[derive(Deserialize)]
struct Text {
    title: String,
    body: String,
}

#[derive(Deserialize)]
struct Case {
    vocab: String,
    question: String,
    excerpts: Vec<Text>,
    ids: Vec<u32>,
}

#[test]
fn the_engine_gives_python_s_ids_on_every_case() {
    let told: BTreeMap<String, Told> = serde_json::from_str(VOCABS).unwrap();
    let vocab = |name: &str| Vocab::new(told[name].words.clone(), told[name].name_runs).unwrap();
    let vocabs: BTreeMap<&str, Vocab> = told.keys().map(|n| (n.as_str(), vocab(n))).collect();
    let cases: Vec<Case> = CASES
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    // Each case under each of the three vocabularies.
    assert_eq!(cases.len() % 3, 0);
    for case in cases {
        let texts = case.excerpts.iter();
        let excerpts: Vec<Excerpt> = texts
            .map(|t| Excerpt {
                id: "",
                title: &t.title,
                body: &t.body,
            })
            .collect();
        let got = vocabs[case.vocab.as_str()].encode(&case.question, &excerpts);
        assert_eq!(
            got, case.ids,
            "{} vocabulary, {:?}",
            case.vocab, case.question
        );
    }
}

#[test]
fn a_vocabulary_without_the_special_tokens_is_refused() {
    let why = Vocab::new(vec!["<pad>".into(), "the".into()], false)
        .err()
        .unwrap()
        .to_string();
    assert!(why.contains("the vocabulary lacks <cls> at 1"), "{why}");
}

fn fixed() -> Vec<String> {
    let told: BTreeMap<String, Told> = serde_json::from_str(VOCABS).unwrap();
    told["plain"].words[..12].to_vec()
}

fn refused(words: Vec<String>) -> String {
    Vocab::new(words, false).err().expect("refused").to_string()
}

#[test]
fn a_vocabulary_python_would_not_build_is_refused() {
    let with = |more: &[&str]| [fixed(), more.iter().map(|w| w.to_string()).collect()].concat();
    // Python reads a date's roles as soon as it has <day>, and fails on <year>.
    assert!(refused(with(&["<day>"])).contains("<day> without <year>"));
    assert!(refused(with(&["a", "a"])).contains("a is in the vocabulary twice"));
    let mut moved = with(&["a"]);
    moved.swap(1, 12);
    assert!(refused(moved).contains("the vocabulary lacks <cls> at 1"));
    assert!(Vocab::new(with(&["<year>", "<day>", "<asked>"]), true).is_ok());
}
