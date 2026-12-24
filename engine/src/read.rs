//! The Read core's answer (`reader.py`): it scores every token, the best
//! body word is taken, and code copies what stands there with its source.
//! The core never writes an answer, so it needs no fact and no digit.

use crate::evaluate::Core;
use crate::math::dot;
use crate::vocab::{Excerpt, readable};
use crate::weights::{Error, Marks};
use crate::words::{is_letters, is_number, starts_upper, words};

/// What was copied where the core pointed, and the source it stands in.
#[derive(Debug, PartialEq)]
pub struct Pointed {
    pub text: String,
    pub source: String,
}

/// Where a body word is among the tokens, the text copied there, its source.
pub type Copy = (usize, String, String);

pub const JUDGES: &str = "an Evaluate core judges, it does not point";
pub const POINTS: &str = "a Read core points at a word, it does not judge";

/// A word in the order the tokens are made, with the source whose body
/// holds it: titles and the question are never an answer.
type Aligned<'a> = Vec<(&'a str, Option<&'a str>)>;

fn aligned<'a>(question: &'a str, excerpts: &[Excerpt<'a>]) -> Aligned<'a> {
    let mut out: Aligned = vec![("<cls>", None)];
    out.extend(words(question).into_iter().map(|w| (w, None)));
    for hit in excerpts {
        out.push(("<src>", None));
        out.extend(words(hit.title).into_iter().map(|w| (w, None)));
        out.push(("<body>", None));
        out.extend(words(hit.body).into_iter().map(|w| (w, Some(hit.id))));
    }
    out
}

/// Body words: after a `<body>` and before the next `<src>`, signs aside.
pub fn candidates(ids: &[u32], marks: Marks) -> Vec<bool> {
    // With no mark yet, PyTorch looks at the first token: kept as it is.
    let mut last = ids.first().copied();
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let mark = id == marks.src || id == marks.body;
        if mark {
            last = Some(id);
        }
        out.push(last == Some(marks.body) && !mark && id != marks.stop && id != marks.pad);
    }
    out
}

/// The number at `at`, or the name starting there with the capitalised
/// words that follow it in the same source ("Kel Dorn").
fn extract<'a>(words: &Aligned<'a>, at: usize) -> (String, Option<&'a str>) {
    let (word, source) = words[at];
    if is_number(word) {
        return (word.to_string(), source);
    }
    let follows = |&&(next, place): &&(&str, Option<&str>)| {
        place == source && starts_upper(next) && is_letters(next)
    };
    let rest = words[at + 1..]
        .iter()
        .take_while(follows)
        .map(|&(next, _)| next);
    let name: Vec<&str> = std::iter::once(word).chain(rest).collect();
    (name.join(" "), source)
}

/// The allowed place with the highest score; the first of them when
/// several share it, as PyTorch's argmax takes it.
fn first_best(scores: &[f32], allowed: &[bool]) -> Option<usize> {
    let better = |best: Option<usize>, at: usize| match best {
        Some(b) if scores[b] >= scores[at] => Some(b),
        _ => Some(at),
    };
    (0..scores.len())
        .filter(|&at| allowed[at])
        .fold(None, better)
}

impl Core {
    fn second(&self) -> Result<&(Vec<f32>, f32), Error> {
        let no_pointer = || Error::Input(JUDGES.into());
        self.bridge.as_ref().ok_or_else(no_pointer)
    }

    /// One score per token from one of the two pointers: what answers the
    /// question, or (`bridge`) the name to search next. Refused when a score
    /// is not a number: weights can be finite and still overflow, and such a
    /// core has no best word.
    pub fn scores(&self, ids: &[u32], bridge: bool) -> Result<Vec<f32>, Error> {
        let second = self.second()?;
        let (weight, bias) = if bridge {
            (&second.0, second.1)
        } else {
            (&self.head.0, self.head.1)
        };
        let rows = self.norm.apply(&self.encoded(ids)?);
        let scores = rows
            .chunks_exact(self.config.d_model)
            .map(|row| dot(row, weight) + bias);
        let scores: Vec<f32> = scores.collect();
        match scores.iter().all(|s| s.is_finite()) {
            true => Ok(scores),
            false => Err(Error::Input("the core's scores are not numbers".into())),
        }
    }

    /// What every body word would give if the core pointed at it: where it
    /// is among the tokens, the text copied, its source.
    pub fn copies(&self, question: &str, excerpts: &[Excerpt]) -> Result<Vec<Copy>, Error> {
        self.second()?;
        let read = readable(question, excerpts, self.config.max_len);
        let ids = self.vocab.encode(question, read);
        self.whole(&ids)?;
        let words = aligned(question, read);
        let allowed = candidates(&ids, self.marks);
        let copy = |at: usize| match extract(&words, at) {
            (text, Some(source)) => Some((at, text, source.to_string())),
            _ => None,
        };
        Ok((0..ids.len())
            .filter(|&at| allowed[at])
            .filter_map(copy)
            .collect())
    }

    /// The answer, or the name to search next, copied at the best body word
    /// with its source; nothing when no body word was read.
    pub fn point(
        &self,
        question: &str,
        excerpts: &[Excerpt],
        bridge: bool,
    ) -> Result<Option<Pointed>, Error> {
        let read = readable(question, excerpts, self.config.max_len);
        let ids = self.vocab.encode(question, read);
        let scores = self.scores(&ids, bridge)?;
        let Some(at) = first_best(&scores, &candidates(&ids, self.marks)) else {
            return Ok(None);
        };
        let (text, source) = extract(&aligned(question, read), at);
        Ok(source.map(|source| Pointed {
            text,
            source: source.to_string(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_two_equal_best_scores_the_first_allowed_one_is_taken() {
        let scores = [9.0, 2.0, 5.0, 5.0, 1.0];
        assert_eq!(
            first_best(&scores, &[false, true, true, true, true]),
            Some(2)
        );
        assert_eq!(first_best(&scores, &[false; 5]), None);
    }

    #[test]
    fn a_name_stops_at_the_end_of_its_source() {
        // The next source's mark stands between two bodies, so a name never
        // runs into another source even when both begin with a capital.
        let words: Aligned = vec![
            ("Kel", Some("s1")),
            ("Dorn", Some("s1")),
            ("Brask", Some("s2")),
        ];
        assert_eq!(extract(&words, 0), ("Kel Dorn".to_string(), Some("s1")));
    }
}
