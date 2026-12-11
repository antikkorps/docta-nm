//! "Same seed and options, same bytes" as a test against a committed digest,
//! not only two runs of one binary: a dependency bump or a formatter change
//! that moves one byte fails here. Plus the two promises the splits rest on:
//! adding worlds never moves existing ones, and a failed run never leaves a
//! half-written split in place of a good one.

use std::path::{Path, PathBuf};
use std::process::Command;

const SPLITS: [&str; 4] = ["train", "val", "test", "ood"];

fn run(dir: &Path, worlds: &str) -> bool {
    Command::new(env!("CARGO_BIN_EXE_docta-worldgen"))
        .args(["--seed", "42", "--worlds", worlds, "--out"])
        .arg(dir)
        .status()
        .expect("binary runs")
        .success()
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("docta-det-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn read(dir: &Path, split: &str) -> String {
    std::fs::read_to_string(dir.join(format!("{split}.jsonl"))).expect("split file exists")
}

/// FNV-1a, 64 bits: fixed by its definition, so the digest cannot move with
/// a toolchain (std's hasher may), and no dependency is needed for it.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Digests of `--seed 42 --worlds 100` with the CLI defaults. A change that
/// is meant to move the bytes updates these (the failure prints all four,
/// ready to paste) and `world.rs`'s `output_is_pinned` in the same commit,
/// and says why in the CHANGELOG; a new option at its default value must
/// never move them.
const GOLDEN: [(&str, u64); 4] = [
    ("train", 0xdcbc_102d_c3f0_6caa),
    ("val", 0x3a25_b722_06f1_453e),
    ("test", 0x09a8_da83_9a6a_fe37),
    ("ood", 0x02f5_00b4_c2ee_c70b),
];

#[test]
fn the_default_splits_match_their_committed_digests() {
    let dir = temp_dir("golden");
    assert!(run(&dir, "100"));
    let got: Vec<(&str, u64)> = GOLDEN
        .iter()
        .map(|(split, _)| (*split, fnv1a(read(&dir, split).as_bytes())))
        .collect();
    let paste: String = got
        .iter()
        .map(|(s, h)| format!("    (\"{s}\", {h:#018x}),\n"))
        .collect();
    assert_eq!(got, GOLDEN, "the splits moved; new digests:\n{paste}");
}

#[test]
fn adding_worlds_never_moves_the_existing_ones() {
    let (few, more) = (temp_dir("few"), temp_dir("more"));
    assert!(run(&few, "60") && run(&more, "120"));
    for split in SPLITS {
        assert!(
            read(&more, split).starts_with(&read(&few, split)),
            "{split} moved"
        );
    }
}

#[test]
fn a_failed_run_leaves_the_previous_splits_untouched() {
    let dir = temp_dir("failed");
    assert!(run(&dir, "20"));
    let before = read(&dir, "train");
    // Checks the order (stage everything, replace last). A failure mid-way
    // (an I/O error, the deliberate panic in questions.rs) cannot be injected
    // without a test hook; it stops before `commit` the same way this does.
    std::fs::create_dir_all(dir.join("test.jsonl.partial")).expect("blocker");
    assert!(!run(&dir, "40"));
    assert_eq!(
        read(&dir, "train"),
        before,
        "train.jsonl was replaced by a failed run"
    );
}
