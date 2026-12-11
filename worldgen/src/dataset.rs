//! Writes a full dataset: one JSONL file per split (train, val, test, ood).

use crate::corpus::{Options, build};
use crate::jsonl::lines;
use crate::seed::world_seed;
use crate::split::{Ratios, Split, assign};
use crate::world::generate_excluding;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    pub seed: u64,
    pub worlds: u64,
    pub ratios: Ratios,
    pub options: Options,
}

/// What a split holds, as the binary reports it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub worlds: u64,
    pub questions: u64,
    /// `--trap-ratio` is a ceiling (one trap per true source, none on a fact
    /// another question uses): this is how many questions really got one.
    pub traps: u64,
}

fn path(out: &Path, split: Split, staged: bool) -> PathBuf {
    let tail = if staged { ".partial" } else { "" };
    out.join(format!("{}.jsonl{tail}", split.as_str()))
}

type Staged = BTreeMap<Split, BufWriter<File>>;

/// One `.partial` file per split: the previous splits stay in place meanwhile.
fn stage(out: &Path) -> io::Result<Staged> {
    fs::create_dir_all(out)?;
    let mut files = BTreeMap::new();
    for split in Split::ALL {
        files.insert(split, BufWriter::new(File::create(path(out, split, true))?));
    }
    Ok(files)
}

/// Replaces the previous splits once every world is written. Each split is
/// always whole; only an interruption between these four renames (a window
/// of microseconds) could leave splits from two runs side by side.
fn commit(out: &Path, mut files: Staged) -> io::Result<()> {
    for file in files.values_mut() {
        file.flush()?;
    }
    drop(files);
    for split in Split::ALL {
        fs::rename(path(out, split, true), path(out, split, false))?;
    }
    Ok(())
}

/// Writes every world to the file of its split; returns what each split holds.
/// Staged, then committed: a failure or a panic mid-way leaves the last good
/// dataset whole, never a half-written split beside full ones.
pub fn write(cfg: &Config, out: &Path) -> io::Result<BTreeMap<Split, Counts>> {
    let mut files = stage(out)?;
    let mut counts: BTreeMap<Split, Counts> =
        Split::ALL.iter().map(|s| (*s, Counts::default())).collect();
    // Depends on the options only: computed once, not per world.
    let extra = crate::corpus::excluded_names(&cfg.options);
    for i in 0..cfg.worlds {
        let seed = world_seed(cfg.seed, i);
        let split = assign(seed, &cfg.ratios);
        let corpus = build(
            generate_excluding(&format!("w_{i:06}"), seed, &extra),
            split,
            &cfg.options,
        );
        let file = files.get_mut(&split).expect("one file per split");
        for line in lines(&corpus, split) {
            writeln!(file, "{line}")?;
        }
        let count = counts.get_mut(&split).expect("one count per split");
        count.worlds += 1;
        count.questions += corpus.questions.len() as u64;
        count.traps += corpus.questions.iter().filter(|q| q.trap.is_some()).count() as u64;
    }
    commit(out, files)?;
    Ok(counts)
}
