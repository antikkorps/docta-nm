//! Hedges: a word real text sets before a value it gives as near, not exact
//! ("founded in about 1432", "a population of roughly 5210"). The value is
//! still the fact (vocabulary, issue #142): Evaluate says enough, Read points
//! at the number, the answer keeps the hedge. Comparing and confronting near
//! values come with the next step.
//!
//! True sentences and false-claim origins take one at the same odds (else a
//! hedge would mark one side of a contradiction); a copy repeats its origin's
//! claim, hedge included. No hedge word is a template word ("some" is, so it
//! is left out): the scorer tells a hedged answer by its phrasing. Seen
//! wording only, on a stream of its own; 0 writes none and moves no draw.

use crate::templates::Written;

/// The world's stream is 1, mentions' 2, frames' 3, common forms' 4, openers' 5.
const STREAM: u64 = 6;

pub const HEDGES: [&str; 4] = ["about ", "around ", "approximately ", "roughly "];

/// The words a name could spell: never drawn as a name when hedges are
/// written (crate::names), drawn as before otherwise.
pub const WORDS: [&str; 4] = ["about", "around", "approximately", "roughly"];

/// The hedges as they open a sentence: a copy repeating one mid-way lowers
/// it (crate::grammar::opening_words), or it would read as a name.
pub const OPENING: [&str; 4] = ["About", "Around", "Approximately", "Roughly"];

/// Whether `template` sets a hedge right before its value.
pub fn is_hedged(template: &str) -> bool {
    let lowered = template.to_lowercase();
    HEDGES
        .iter()
        .any(|h| lowered.contains(&format!("{h}{{o}}")))
}

/// `w` with `hedge` before its value `value`, or none when the value cannot be
/// placed once for sure (the template or the text holding it other than once).
pub fn hedged(hedge: &str, w: &Written, value: &str) -> Option<Written> {
    let at = once(&w.text, value)?;
    (w.template.matches("{o}").count() == 1).then_some(())?;
    let template = w.template.replacen(
        "{o}",
        &format!("{}{{o}}", cased(hedge, w.template.starts_with("{o}"))),
        1,
    );
    let text = format!(
        "{}{}{}",
        &w.text[..at],
        cased(hedge, at == 0),
        &w.text[at..]
    );
    Some(Written { text, template })
}

/// Where `value` stands in `text`, when it stands there once as a whole number.
pub(crate) fn once(text: &str, value: &str) -> Option<usize> {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let mut found = text.match_indices(value).filter(|(i, _)| {
        !digit(text[..*i].chars().next_back()) && !digit(text[i + value.len()..].chars().next())
    });
    let (at, _) = found.next()?;
    found.next().is_none().then_some(at)
}

/// `hedge` with a capital when it opens the sentence.
fn cased(hedge: &str, opens: bool) -> String {
    match opens {
        true => crate::grammar::upper_first(hedge),
        false => hedge.to_string(),
    }
}

/// The hedges' own draws (one for the next sentence giving a number).
pub fn draws(world_seed: u64, weight: f64) -> crate::draws::WeightedDraws {
    crate::draws::WeightedDraws::new(world_seed, STREAM, weight, &HEDGES)
}
