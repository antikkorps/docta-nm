//! Which token each name of the question takes (`words.py`): its rank, the
//! shared `<name>`, or the asked option's own token.

use std::collections::HashMap;

use crate::words::{names, starts_upper, strip, words};

pub const MAX_NAMES: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Named {
    Rank(usize),
    /// A word two names share tells them apart no more.
    Shared,
    Asked,
    Unknown,
}

pub type Ranks<'a> = HashMap<&'a str, Named>;

fn rank(n: usize) -> Named {
    Named::Rank(n.min(MAX_NAMES - 1))
}

/// The question's names, except its opening word unless `opener_named`,
/// with where each starts and ends in the stripped question.
fn found(question: &str, opener_named: bool) -> (&str, Vec<(usize, usize)>) {
    let question = strip(question);
    let all = names(question).into_iter();
    (
        question,
        all.filter(|&(start, _)| start > 0 || opener_named)
            .collect(),
    )
}

/// Each name its own rank, in order of appearance; the asked option takes
/// none, so the other one is ranked first whichever was named first.
pub fn by_name<'a>(question: &'a str, opener_named: bool, asked: &[&str]) -> Ranks<'a> {
    let (question, spans) = found(question, opener_named);
    let mut ranks = Ranks::new();
    for name in spans.into_iter().map(|(start, end)| &question[start..end]) {
        if !asked.contains(&name) && !ranks.contains_key(name) {
            ranks.insert(name, rank(ranks.len()));
        }
    }
    ranks
}

/// Each word takes its whole name's rank: capitalised words with only
/// spaces between them are one name ("Kelda Bridge").
pub fn by_run<'a>(question: &'a str, opener_named: bool) -> Ranks<'a> {
    let (question, spans) = found(question, opener_named);
    let mut runs: Vec<Vec<&str>> = Vec::new();
    let mut last: Option<usize> = None;
    for (start, end) in spans {
        let between = last.map(|l| &question[l..start]);
        let joined = between.is_some_and(|b| !b.is_empty() && strip(b).is_empty());
        match runs.last_mut().filter(|_| joined) {
            Some(run) => run.push(&question[start..end]),
            None => runs.push(vec![&question[start..end]]),
        }
        last = Some(end);
    }
    ranked(runs)
}

fn ranked(runs: Vec<Vec<&str>>) -> Ranks<'_> {
    let mut of_run: Vec<(Vec<&str>, Named)> = Vec::new();
    let mut out = Ranks::new();
    for run in runs {
        let known = of_run
            .iter()
            .find(|(r, _)| *r == run)
            .map(|&(_, named)| named);
        let named = known.unwrap_or(rank(of_run.len()));
        if known.is_none() {
            of_run.push((run.clone(), named));
        }
        for word in run {
            let kept = out.get(word).is_none_or(|&had| had == named);
            out.insert(word, if kept { named } else { Named::Shared });
        }
    }
    out
}

/// The words of the option a comparison is asked about, named again after
/// the question mark: names the question holds once.
pub fn asked_option(question: &str) -> Vec<&str> {
    let Some(mark) = question.rfind('?') else {
        return Vec::new();
    };
    let before = words(&question[..mark]);
    let held = |word: &str| before.iter().filter(|&&w| w == word).count();
    let option = words(&question[mark + 1..])
        .into_iter()
        .filter(|w| starts_upper(w));
    let option: Vec<&str> = option.collect();
    if option.iter().any(|w| held(w) == 0) {
        return Vec::new();
    }
    option.into_iter().filter(|w| held(w) == 1).collect()
}
