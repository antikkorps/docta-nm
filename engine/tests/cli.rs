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
    // 64 tokens at most: 770 bytes. Ten megabytes with no line end.
    let out = run(&["evaluate", CORE], &"1, ".repeat(3_500_000));
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("line 1: longer than 770 bytes")
    );
}
