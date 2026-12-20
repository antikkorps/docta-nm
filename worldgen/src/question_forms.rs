//! A question said in a form: a lead before it, a close after it, or both.
//!
//! A source sentence is written by a grammar, thousands of forms per
//! predicate; a question came from a list of three, then six. On val's one
//! held wording per predicate a Read core moved by tens of points from one
//! epoch to the next, and three more wordings narrowed the result without
//! making an unseen sentence safe (experiments/comparison-wordings,
//! 2026-12-19). Here a clause, the question as asked until now, takes the
//! forms every question shares: its words do not change, what stands before
//! and after them does.
//!
//! A form writes no word a source writes: the search reads the question's
//! own words, and a word of the sources would bring other excerpts
//! (docs/design-question-grammar.md). val and ood say the seen forms and a
//! lead and a close of their own; 0 writes none.

use crate::corpus::Question;
use crate::split::Wording;
use rand::rngs::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

/// What a seen question may be led by; each ends on its colon and space.
pub const LEADS: [&str; 20] = [
    "I wonder: ",
    "Please answer: ",
    "My question: ",
    "Simply answer: ",
    "I am asking: ",
    "Answer me: ",
    "Kindly answer: ",
    "Your answer, please: ",
    "Question: ",
    "I am curious: ",
    "Just answer: ",
    "Briefly: ",
    "Quickly: ",
    "Honestly: ",
    "Help me: ",
    "Excuse me: ",
    "Quick question: ",
    "Please help me: ",
    "Answer briefly: ",
    "Answer honestly: ",
];

/// What a seen question may close on, in place of its question mark.
pub const CLOSES: [&str; 13] = [
    ", I wonder?",
    ", please?",
    ", you think?",
    ", I am asking?",
    ", your guess?",
    ", kindly?",
    ", you reckon?",
    ", honestly?",
    ", quickly?",
    ", briefly?",
    ", my friend?",
    ", help me?",
    ", excuse me?",
];

/// val's own lead and close, and ood's: said by no other split, so each
/// judges a form never read beside its clause never read. They say the seen
/// forms' words in an order of their own: a word train never says would
/// test vocabulary, not the form.
pub const VAL_LEAD: &str = "Please, my question: ";
pub const VAL_CLOSE: &str = ", I am curious?";
pub const OOD_LEAD: &str = "I am asking you: ";
pub const OOD_CLOSE: &str = ", answer me?";

/// The leads a split of this wording says: the seen ones, then its own.
pub fn leads(wording: Wording) -> Vec<&'static str> {
    let own = match wording {
        Wording::Seen => None,
        Wording::ValHeld => Some(VAL_LEAD),
        Wording::OodHeld => Some(OOD_LEAD),
    };
    LEADS.iter().copied().chain(own).collect()
}

/// The closes a split of this wording says: the seen ones, then its own.
pub fn closes(wording: Wording) -> Vec<&'static str> {
    let own = match wording {
        Wording::Seen => None,
        Wording::ValHeld => Some(VAL_CLOSE),
        Wording::OodHeld => Some(OOD_CLOSE),
    };
    CLOSES.iter().copied().chain(own).collect()
}

/// A question (its text and its template) led by `lead` and closed by
/// `close`, where given. After a lead the question no longer opens the
/// sentence: its first word loses its capital, unless it is the subject's
/// name, which the template tells, or "I".
pub fn formed(
    text: &str,
    template: &str,
    lead: Option<&str>,
    close: Option<&str>,
) -> (String, String) {
    let named = template.starts_with("{s}") || template.starts_with("I ");
    let lower = lead.is_some() && !named;
    let say = |clause: &str| {
        let body = clause
            .strip_suffix('?')
            .expect("a question ends on its mark");
        let body = if lower {
            lower_first(body)
        } else {
            body.to_string()
        };
        format!("{}{body}{}", lead.unwrap_or(""), close.unwrap_or("?"))
    };
    (say(text), say(template))
}

fn lower_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_ascii_lowercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

// Mixed into the world seed ("quesform" in ASCII): the forms' own stream.
const STREAM: u64 = 0x7175_6573_666f_726d;

/// Whether two of a lead, a close and a clause share a word of their own
/// ("I wonder: ..., I wonder?", "My question: my question concerns ..."):
/// said together they stutter.
fn echoes(lead: &str, close: &str) -> bool {
    let own = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| w.len() > 3)
            .map(str::to_ascii_lowercase)
            .collect()
    };
    let closing = own(close);
    own(lead).iter().any(|w| closing.contains(w))
}

type Form = (Option<&'static str>, Option<&'static str>);

/// Every form of a wording: a lead alone, a close alone, and each pair that
/// does not stutter.
fn forms(wording: Wording) -> Vec<Form> {
    let (leads, closes) = (leads(wording), closes(wording));
    let alone = leads.iter().map(|l| (Some(*l), None));
    let closing = closes.iter().map(|c| (None, Some(*c)));
    let pairs = leads.iter().flat_map(|l| {
        closes
            .iter()
            .filter(move |c| !echoes(l, c))
            .map(move |c| (Some(*l), Some(*c)))
    });
    alone.chain(closing).chain(pairs).collect()
}

/// Says a share `weight` of the questions in a form of their wording. Both coins are
/// asked for every question, so one question's form never depends on
/// whether another took one. A lead or a close that echoes the clause is
/// left out; the question may then stay bare.
pub fn apply(world_seed: u64, questions: &mut [Question], (weight, wording): (f64, Wording)) {
    if weight <= 0.0 {
        return;
    }
    let mut rng = ChaCha8Rng::seed_from_u64(world_seed ^ STREAM);
    let all = forms(wording);
    for q in questions.iter_mut() {
        let (taken, which) = (rng.random_bool(weight), rng.random_range(0..all.len()));
        if taken {
            let (lead, close) = all[which];
            let fits = |part: &&str| !echoes(part, &q.template);
            let (lead, close) = (lead.filter(fits), close.filter(fits));
            (q.text, q.template) = formed(&q.text, &q.template, lead, close);
        }
    }
}
