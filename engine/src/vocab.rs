//! A question and its excerpts as the token ids a core reads (`words.py`,
//! `Vocab.tokens`): vocabulary words, numbers, names by rank, and what the
//! core's own vocabulary says it reads besides (a date's roles, the asked
//! option).

use std::collections::HashMap;

use crate::dates::{Role, roles};
use crate::ranks::{MAX_NAMES, Named, Ranks, asked_option, by_name, by_run};
use crate::unicode::lower;
use crate::weights::Error;
use crate::words::{is_number, starts_upper, words};

pub struct Excerpt<'a> {
    pub title: &'a str,
    pub body: &'a str,
}

/// The excerpts the core can read whole, in search order, up to the first
/// that no longer fits (`reading.py`, `readable`): an excerpt never read
/// must not count toward enough.
pub fn readable<'a, 'b>(
    question: &str,
    excerpts: &'a [Excerpt<'b>],
    max_len: usize,
) -> &'a [Excerpt<'b>] {
    let mut length = 1 + words(question).len();
    let mut kept = 0;
    for hit in excerpts {
        length += 2 + words(hit.title).len() + words(hit.body).len();
        if length > max_len {
            break;
        }
        kept += 1;
    }
    &excerpts[..kept]
}

pub struct Vocab {
    index: HashMap<String, u32>,
    name_runs: bool,
    /// Present when the vocabulary holds them: the core says by its own
    /// words whether it reads a date's roles and the asked option.
    day_year: Option<(u32, u32)>,
    asked: Option<u32>,
    ranks: [u32; MAX_NAMES],
}

impl Vocab {
    /// The vocabulary a core was trained with, words in id order.
    pub fn new(words: Vec<String>, name_runs: bool) -> Result<Self, Error> {
        let index: HashMap<String, u32> = words.into_iter().zip(0..).collect();
        let id = |token: &str| index.get(token).copied();
        let must = |token: &str| {
            id(token).ok_or_else(|| Error::Format(format!("the vocabulary lacks {token}")))
        };
        for token in [
            "<pad>", "<cls>", "<unk>", "<num>", "<name>", "<src>", "<body>", "<stop>",
        ] {
            must(token)?;
        }
        let mut ranks = [0; MAX_NAMES];
        for (k, rank) in ranks.iter_mut().enumerate() {
            *rank = must(&format!("<name_{}>", k + 1))?;
        }
        let day_year = id("<day>").zip(id("<year>"));
        Ok(Self {
            asked: id("<asked>"),
            day_year,
            ranks,
            name_runs,
            index,
        })
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    fn id(&self, token: &str) -> u32 {
        self.index[token]
    }

    pub fn encode(&self, question: &str, excerpts: &[Excerpt]) -> Vec<u32> {
        let ranks = self.ranks_of(question, excerpts);
        let mut out = vec![self.id("<cls>")];
        self.words_of(question, &ranks, &mut out);
        for hit in excerpts {
            out.push(self.id("<src>"));
            self.words_of(hit.title, &ranks, &mut out);
            out.push(self.id("<body>"));
            self.words_of(hit.body, &ranks, &mut out);
        }
        out
    }

    fn ranks_of<'a>(&self, question: &'a str, excerpts: &[Excerpt]) -> Ranks<'a> {
        let opener = words(question).first().copied().unwrap_or("");
        let known = self.index.contains_key(&lower(opener));
        // An opening word the vocabulary lacks is a name when the excerpts
        // write it too; an unseen question word ("When") almost never is.
        let written =
            |h: &Excerpt| words(h.title).contains(&opener) || words(h.body).contains(&opener);
        let named = !known && excerpts.iter().any(written);
        let asked = if self.asked.is_some() {
            asked_option(question)
        } else {
            Vec::new()
        };
        let mut ranks = match self.name_runs {
            true => by_run(question, named),
            false => by_name(question, named, &asked),
        };
        ranks.extend(asked.into_iter().map(|word| (word, Named::Asked)));
        if !known {
            ranks.entry(opener).or_insert(Named::Unknown);
        }
        ranks
    }

    fn words_of(&self, text: &str, ranks: &Ranks, out: &mut Vec<u32>) {
        let words = words(text);
        let dated = if self.day_year.is_some() {
            roles(&words)
        } else {
            Default::default()
        };
        for (at, word) in words.iter().enumerate() {
            out.push(match (dated.get(&at), self.day_year) {
                (Some(Role::Day), Some((day, _))) => day,
                (Some(Role::Year), Some((_, year))) => year,
                _ => self.token(word, ranks),
            });
        }
    }

    fn token(&self, word: &str, ranks: &Ranks) -> u32 {
        if is_number(word) {
            return self.id("<num>");
        }
        if word == "." {
            return self.id("<stop>");
        }
        match ranks.get(word) {
            Some(Named::Rank(k)) => return self.ranks[*k],
            Some(Named::Shared) => return self.id("<name>"),
            Some(Named::Asked) => return self.asked.unwrap_or(self.id("<name>")),
            Some(Named::Unknown) => return self.id("<unk>"),
            None => {}
        }
        let known = self.index.get(&lower(word)).copied();
        known.unwrap_or_else(|| {
            self.id(if starts_upper(word) {
                "<name>"
            } else {
                "<unk>"
            })
        })
    }
}
