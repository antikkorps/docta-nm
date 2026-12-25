//! End-to-end checks on the files the binary writes.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

const SPLITS: [&str; 4] = ["train", "val", "test", "ood"];

fn run(dir: &Path, extra: &[&str]) -> bool {
    Command::new(env!("CARGO_BIN_EXE_docta-worldgen"))
        .args(["--seed", "42", "--worlds", "300", "--out"])
        .arg(dir)
        .args(extra)
        .status()
        .expect("binary runs")
        .success()
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("docta-cli-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn read(dir: &Path, split: &str) -> String {
    std::fs::read_to_string(dir.join(format!("{split}.jsonl"))).expect("split file exists")
}

#[test]
fn same_seed_gives_byte_identical_files() {
    let (a, b) = (temp_dir("a"), temp_dir("b"));
    assert!(run(&a, &[]) && run(&b, &[]));
    for split in SPLITS {
        assert_eq!(read(&a, split), read(&b, split), "{split}.jsonl differs");
    }
}

#[test]
fn every_line_is_v6_json_and_worlds_never_cross_splits() {
    let dir = temp_dir("lines");
    assert!(run(&dir, &[]));
    let mut owner: BTreeMap<String, &str> = BTreeMap::new();
    for split in SPLITS {
        let mut declared = BTreeSet::new();
        for line in read(&dir, split).lines() {
            let v: Value = serde_json::from_str(line).expect("valid JSON");
            assert_eq!(v["schema"], "v6");
            let id = v["world_id"].as_str().expect("world_id").to_string();
            match v["type"].as_str() {
                Some("world") => {
                    assert_eq!(v["split"], split);
                    assert!(
                        owner.insert(id.clone(), split).is_none(),
                        "{id} in two splits"
                    );
                    declared.insert(id);
                }
                Some("source" | "question") => {
                    assert!(declared.contains(&id), "{id} before its world")
                }
                other => panic!("unknown record type {other:?}"),
            }
        }
    }
    assert_eq!(owner.len(), 300);
}

#[test]
fn invalid_options_fail() {
    let dir = temp_dir("bad");
    assert!(!run(&dir, &["--split-ratio", "0.5,0.1"]));
    assert!(!run(&dir, &["--unanswerable-ratio", "1.5"]));
    assert!(!run(&dir, &["--max-hops", "3"]));
}

/// `--trap-ratio` is a ceiling (one trap per true source, no trap on a fact
/// another question uses), so the binary reports how many questions really
/// got one, and that count must be what the file holds.
#[test]
fn the_real_trap_count_is_reported_per_split() {
    let dir = temp_dir("traps");
    let output = Command::new(env!("CARGO_BIN_EXE_docta-worldgen"))
        .args(["--seed", "42", "--worlds", "300", "--out"])
        .arg(&dir)
        .output()
        .expect("binary runs");
    let report = String::from_utf8(output.stderr).expect("utf-8");
    for split in SPLITS {
        let traps = read(&dir, split)
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).expect("valid JSON"))
            .filter(|v| v["type"] == "question" && !v["trap"].is_null())
            .count();
        let line = report
            .lines()
            .find(|l| l.starts_with(&format!("{split}:")))
            .expect("a line per split");
        assert!(line.contains(&format!(", {traps} with a trap")), "{line}");
    }
}

#[test]
fn emit_names_writes_one_seeded_name_per_line_and_stops() {
    let dir = temp_dir("names");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let file = dir.join("names.txt");
    let ok = Command::new(env!("CARGO_BIN_EXE_docta-worldgen"))
        .args(["--seed", "7", "--names", "50", "--emit-names"])
        .arg(&file)
        .status()
        .expect("binary runs")
        .success();
    assert!(ok);
    let text = std::fs::read_to_string(&file).expect("names written");
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        docta_worldgen::pool::pool(7, 50)
    );
    assert!(!dir.join("train.jsonl").exists(), "no worlds written");
}

#[test]
fn mention_rate_zero_writes_the_same_worlds_without_mentions() {
    // The structures are measured with mentions off on the very worlds the
    // default writes (docs/design-sentence-structures.md).
    let (on, off) = (temp_dir("mentions-on"), temp_dir("mentions-off"));
    assert!(run(&on, &[]) && run(&off, &["--mention-rate", "0"]));
    for split in SPLITS {
        let (a, b) = (read(&on, split), read(&off, split));
        assert!(
            a.contains("\"mention\":{") && !b.contains("\"mention\":{"),
            "{split}"
        );
        let questions = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|l| l.contains("\"type\":\"question\""))
                .map(String::from)
                .collect()
        };
        assert_eq!(questions(&a), questions(&b), "{split}");
    }
    assert!(!run(&temp_dir("mentions-bad"), &["--mention-rate", "1.5"]));
}

#[test]
fn negation_weight_adds_negated_facts_their_sentences_and_their_questions() {
    let (plain, zero, half) = (
        temp_dir("neg-none"),
        temp_dir("neg-zero"),
        temp_dir("neg-half"),
    );
    assert!(run(&plain, &[]) && run(&zero, &["--negation-weight", "0"]));
    assert!(run(&half, &["--negation-weight", "0.5"]));
    for split in SPLITS {
        assert_eq!(
            read(&plain, split),
            read(&zero, split),
            "{split}: a weight of 0 moved a byte"
        );
        let (before, after) = (read(&plain, split), read(&half, split));
        assert!(!before.contains("\"negated\":true"));
        assert!(after.contains("\"negated\":true"), "{split} denies nothing");
        // The sources gain the sentences that deny
        // (tests/negated_sentences.rs).
        let of = |text: &str, kind: &str| -> Vec<String> {
            let tag = format!("\"type\":\"{kind}\"");
            let kept = text.lines().filter(|l| l.contains(&tag));
            kept.map(String::from).collect()
        };
        // A world keeps its questions, some of them turned to ask a denial
        // (tests/negated_questions.rs).
        let (asked, now) = (of(&before, "question"), of(&after, "question"));
        assert_eq!(asked.len(), now.len(), "{split}: a question is lost");
        let denying = |l: &&String| l.contains(" not ") || l.contains(" never ");
        assert_eq!(asked.iter().filter(denying).count(), 0);
        assert!(
            now.iter().any(|l| denying(&l)),
            "{split}: no question denies"
        );
        // More than before: a mention already writes "not to be confused".
        let denying = |text: &str| -> usize {
            let sources = of(text, "source");
            sources.iter().filter(|l| l.contains(" not ")).count()
        };
        assert!(
            denying(&after) > denying(&before),
            "{split}: no source denies"
        );
    }
    assert!(!run(&temp_dir("neg-bad"), &["--negation-weight", "1.5"]));
}
