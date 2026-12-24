//! The program: one line of ids in, one logit out, and an error in one line.

use std::io::Write;
use std::process::{Command, Output, Stdio};

const CORE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/tiny.core");

fn run(args: &[&str], input: &str) -> Output {
    let program = Command::new(env!("CARGO_BIN_EXE_docta-engine"));
    let mut child = { program }
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The program may stop before reading all of a long input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

#[test]
fn each_line_of_ids_gives_one_logit() {
    let out = run(&["evaluate", CORE], "[1, 11, 27, 5, 6, 36, 7]\n[1, 9]\n");
    assert!(out.status.success());
    let logits: Vec<f32> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| l.parse().unwrap())
        .collect();
    assert_eq!(logits.len(), 2);
}

#[test]
fn a_wrong_call_or_a_wrong_line_is_an_error_in_one_line() {
    assert_eq!(run(&["evaluate"], "").status.code(), Some(2));
    assert_eq!(run(&["judge", CORE], "").status.code(), Some(2));
    let out = run(&["evaluate", CORE], "[1, 9]\n[1, 99]\n");
    assert_eq!(out.status.code(), Some(1));
    let said = String::from_utf8(out.stderr).unwrap();
    assert_eq!(
        said,
        "docta-engine: line 2: the core cannot read this: token 99 is not in its vocabulary\n"
    );
    assert_eq!(
        run(&["evaluate", "no-such-file"], "").status.code(),
        Some(1)
    );
}

#[test]
fn a_line_longer_than_the_core_could_read_is_refused_unread() {
    // Ten megabytes with no line end, for a megabyte allowed.
    let out = run(&["evaluate", CORE], &"1, ".repeat(3_500_000));
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("line 1: longer than 1048576 bytes")
    );
}

#[test]
fn a_question_as_text_gives_the_ids_then_the_logit() {
    let asked = r#"{"question": "Who founded Varnelle?", "excerpts": [{"title": "Atlas", "body": "Varnelle was founded in 1432."}]}"#;
    let ids = run(&["tokens", CORE], &format!("{asked}\n"));
    assert!(ids.status.success());
    let ids = String::from_utf8(ids.stdout).unwrap();
    assert!(
        ids.starts_with("[1,") && ids.trim_end().ends_with(']'),
        "{ids}"
    );
    let from_text = run(&["evaluate", CORE], &format!("{asked}\n")).stdout;
    let from_ids = run(&["evaluate", CORE], &ids).stdout;
    assert!(!from_text.is_empty());
    assert_eq!(from_text, from_ids);
}

#[test]
fn a_line_cut_inside_a_character_is_still_only_too_long() {
    let out = run(&["evaluate", CORE], &"é".repeat(1 << 20));
    assert_eq!(out.status.code(), Some(1));
    let said = String::from_utf8(out.stderr).unwrap();
    assert_eq!(said, "docta-engine: line 1: longer than 1048576 bytes\n");
}

#[test]
fn a_line_that_is_no_question_says_so_once() {
    let out = run(&["evaluate", CORE], "[1, 9]\n\n[1, 9]\n");
    assert_eq!(out.status.code(), Some(1));
    let said = String::from_utf8(out.stderr).unwrap();
    assert_eq!(
        said,
        "docta-engine: line 2: not a question: EOF while parsing a value\n"
    );
}

const READ: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/read.core");
const ASKED: &str = r#""question": "Who founded Varnelle?", "excerpts": [{"source_id": "s8", "title": "Atlas of Varnelle", "body": "Varnelle was founded in 1432 by Orlan Teste. The year is 1432."}]"#;

fn said(command: &str, core: &str, line: &str) -> (Option<i32>, String, String) {
    let out = run(&[command, core], &format!("{line}\n"));
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    (out.status.code(), text(out.stdout), text(out.stderr))
}

#[test]
fn a_read_core_answers_what_it_copies_and_from_where() {
    let (code, answer, _) = said("read", READ, &format!("{{{ASKED}}}"));
    assert_eq!(code, Some(0));
    let (_, copies, _) = said("copies", READ, &format!("{{{ASKED}}}"));
    let copies: Vec<(usize, String, String)> = serde_json::from_str(&copies).unwrap();
    let (text, source): (String, String) = serde_json::from_str(&answer).unwrap();
    // The answer is one of the body words' copies, from the source named.
    assert!(copies.iter().any(|(_, t, s)| *t == text && *s == source) && source == "s8");
    assert!(copies.iter().any(|(_, t, _)| t == "Orlan Teste"));
    // No body word to point at: nothing is answered, and it is said so.
    assert_eq!(
        said("read", READ, r#"{"question": "?", "excerpts": []}"#).1,
        "null\n"
    );
}

#[test]
fn the_pointer_asked_is_the_one_that_answers() {
    let scores = |bridge: bool| {
        said(
            "scores",
            READ,
            &format!("{{{ASKED}, \"bridge\": {bridge}}}"),
        )
        .1
    };
    let (answer, next): (Vec<f32>, Vec<f32>) = (
        serde_json::from_str(&scores(false)).unwrap(),
        serde_json::from_str(&scores(true)).unwrap(),
    );
    assert_eq!(answer.len(), next.len());
    assert_ne!(answer, next);
    assert_eq!(
        scores(false),
        said("scores", READ, &format!("{{{ASKED}}}")).1
    );
}

#[test]
fn a_core_is_refused_what_its_kind_does_not_answer_before_any_line() {
    for command in ["read", "scores", "copies"] {
        let (code, _, why) = said(command, CORE, "");
        assert_eq!(code, Some(1), "{command}");
        assert_eq!(
            why,
            format!("docta-engine: {CORE}: an Evaluate core judges, it does not point\n")
        );
    }
    let (code, _, why) = said("evaluate", READ, "");
    assert_eq!(
        (code, why.contains("a Read core points at a word")),
        (Some(1), true)
    );
}

#[test]
fn a_source_with_no_name_cannot_be_cited() {
    let nameless = r#"{"question": "Who?", "excerpts": [{"title": "A", "body": "Kel Dorn"}]}"#;
    let (code, _, why) = said("read", READ, nameless);
    assert_eq!(code, Some(1));
    assert!(
        why.contains("line 1: an excerpt has no source_id to cite"),
        "{why}"
    );
    assert_eq!(said("tokens", READ, nameless).0, Some(0));
    assert_eq!(said("read", READ, "[1, 9]").0, Some(1));
}
