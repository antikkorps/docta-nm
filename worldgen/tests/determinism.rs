//! "Same seed and options, same bytes" as a test against a committed digest,
//! not only two runs of one binary: a dependency bump or a formatter change
//! that moves one byte fails here. Plus the two promises the splits rest on:
//! adding worlds never moves existing ones, and a failed run never leaves a
//! half-written split in place of a good one.

use std::path::{Path, PathBuf};
use std::process::Command;

const SPLITS: [&str; 4] = ["train", "val", "test", "ood"];

fn run(dir: &Path, worlds: &str) -> bool {
    run_with(dir, worlds, &[])
}

fn run_with(dir: &Path, worlds: &str, options: &[&str]) -> bool {
    Command::new(env!("CARGO_BIN_EXE_docta-worldgen"))
        .args(["--seed", "42", "--worlds", worlds])
        .args(options)
        .arg("--out")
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
    ("train", 0x1b74_e6c2_a825_0812),
    ("val", 0xd661_2a2b_e18e_7091),
    ("test", 0x9ee7_6491_b469_f2a8),
    ("ood", 0xf854_3872_0163_594a),
];

/// The vocabulary steps before the verbal forms, each at the weight the
/// loop of record uses (recipes/loop.toml at 0.0.3: frames, common forms,
/// openers, hedges, joiners; no mention).
const STEPS: [&str; 12] = [
    "--mention-rate",
    "0",
    "--frame-weight",
    "0.25",
    "--common-weight",
    "0.25",
    "--opener-weight",
    "0.25",
    "--hedge-weight",
    "0.25",
    "--joined-weight",
    "0.25",
]; // fmt: skip

/// Digests of `--seed 42 --worlds 100` with STEPS. The defaults leave most
/// steps off, so GOLDEN alone would not see a later step move an earlier
/// one's draws: a step added at weight 0 must never move these. val and ood
/// are what they were before the verbal forms existed; train and test moved
/// once since, on purpose: false claims now take a common form as often as
/// true sentences (they took none, so the form marked the true side). All
/// four, like GOLDEN, moved once more with JSONL v5, by the format alone:
/// the files were checked equal to the old ones plus the `negated` field;
/// and again with JSONL v6, checked equal to v5's plus `absent_facts`.
const GOLDEN_STEPS: [(&str, u64); 4] = [
    ("train", 0xb60d_b47a_234d_5643),
    ("val", 0xc7fa_7f86_04c9_d930),
    ("test", 0x2632_b533_91d3_2895),
    ("ood", 0x7820_ad72_f7f0_ba4e),
];

fn digests(dir: &Path) -> Vec<(&'static str, u64)> {
    SPLITS
        .iter()
        .map(|split| (*split, fnv1a(read(dir, split).as_bytes())))
        .collect()
}

fn paste(got: &[(&str, u64)]) -> String {
    got.iter()
        .map(|(s, h)| format!("    (\"{s}\", {h:#018x}),\n"))
        .collect()
}

#[test]
fn the_default_splits_match_their_committed_digests() {
    let dir = temp_dir("golden");
    assert!(run(&dir, "100"));
    let got = digests(&dir);
    assert_eq!(
        got,
        GOLDEN,
        "the splits moved; new digests:\n{}",
        paste(&got)
    );
}

#[test]
fn the_earlier_steps_splits_match_their_committed_digests() {
    let dir = temp_dir("golden-steps");
    assert!(run_with(&dir, "100", &STEPS));
    let got = digests(&dir);
    assert_eq!(
        got,
        GOLDEN_STEPS,
        "the splits moved; new digests:\n{}",
        paste(&got)
    );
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
