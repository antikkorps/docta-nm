//! Val's and ood's sentence structures, for the guards that keep a shared
//! wording from writing one (shared frames, common forms).

use docta_worldgen::model::Pred;
use docta_worldgen::shared_frames::key;

/// Val's and ood's clauses (`clauses.rs`), their carrier noun and unit as N.
pub const HELD: [(Pred, &str); 18] = [
    (Pred::FoundedIn, "in {o}, {s} was founded."),
    (Pred::FoundedIn, "{s} has a N of {o}."),
    (Pred::Population, "the N of {s} is {o}."),
    (Pred::Population, "{s} has {o} N."),
    (Pred::BasedIn, "the N of {s} is {o}."),
    (Pred::BasedIn, "{s} sits in {o}."),
    (Pred::BornIn, "{o} is the year {s} was born."),
    (Pred::BornIn, "the N of {s} dates back to {o}."),
    (Pred::LivesIn, "the N of {s} is {o}."),
    (Pred::LivesIn, "{o} is the N of {s}."),
    (Pred::MemberOf, "{o} is the N of {s}."),
    (Pred::MemberOf, "{o} is N to {s}."),
    (Pred::Elevation, "the N of {s} is {o} N."),
    (Pred::Elevation, "{s} stands {o} N above sea level."),
    (Pred::Members, "{o} N belong to {s}."),
    (Pred::Members, "at the last census, {s} had {o} N."),
    (Pred::Height, "{s} stands at {o} N."),
    (Pred::Height, "at {o} N stands {s}."),
];

/// A pronoun form's key with the pronoun back as its subject, so it compares
/// with a held-out clause's ("its N" is "the N of {s}").
pub fn named_key(pred: Pred, form: &str) -> String {
    let k = key(pred, form);
    let k = ["its", "his", "her", "their"]
        .iter()
        .fold(k, |k, p| k.replace(&format!("{p} N"), "the N of {s}"));
    ["it ", "he ", "she ", "they "]
        .iter()
        .fold(k, |k, p| match k.strip_prefix(*p) {
            Some(rest) => format!("{{s}} {rest}"),
            None => k,
        })
}
