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

#[test]
fn a_read_core_answers_what_it_copies_and_from_where() {
    let core = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/read.core");
    let asked = r#"{"question": "Who founded Varnelle?", "excerpts": [{"source_id": "s8", "title": "Atlas", "body": "Varnelle was founded in 1432."}]}"#;
    let out = run(
        &["read", core],
        &format!("{asked}\n{{\"question\": \"?\", \"excerpts\": []}}\n"),
    );
    assert!(out.status.success());
    let said = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = said.lines().collect();
    let first: (String, String) = serde_json::from_str(lines[0]).unwrap();
    assert!(
        "Varnelle was founded in 1432".contains(&first.0) && first.1 == "s8",
        "{said}"
    );
    // No body word to point at: nothing is answered, and it is said so.
    assert_eq!(lines[1], "null");
    let refused = run(&["read", core], "[1, 9]\n");
    assert_eq!(refused.status.code(), Some(1));
}
