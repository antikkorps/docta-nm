//! Shared frames: generic sentences whose carrier noun is a slot, written for
//! several predicates of one kind, so a sentence's structure stops telling
//! its predicate (docs/design-sentence-structures.md).

mod common;

use common::{DEFAULT, corpora_in, corpora_n};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::model::{Kind, Pred};
use docta_worldgen::pronouns::Pronoun;
use docta_worldgen::shared_frames::{FRAMES, clauses, frame_forms, is_shared, key};
use docta_worldgen::split::Split;
use docta_worldgen::templates::{Written, by_pronoun};

const NO_FRAMES: Options = Options {
    frame_weight: 0.0,
    ..DEFAULT
};

/// Val's and ood's clauses (`clauses.rs`), their carrier noun and unit as N.
const HELD: [(Pred, &str); 18] = [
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

#[test]
fn a_frame_serves_no_predicate_of_a_kind_or_at_least_two() {
    // One predicate alone in a frame would own its structure again.
    for frame in FRAMES {
        for kind in [Kind::City, Kind::Guild, Kind::Person] {
            let n = kind
                .preds()
                .iter()
                .filter(|p| frame.preds.contains(p))
                .count();
            assert!(
                n == 0 || n >= 2,
                "{} serves {n} {kind:?} predicate",
                frame.template
            );
        }
    }
}

#[test]
fn no_frame_writes_a_predicate_in_its_val_or_ood_structure() {
    for (pred, held) in HELD {
        for clause in clauses(pred) {
            assert_ne!(key(pred, &clause), held, "{pred:?}: {clause}");
        }
    }
}

#[test]
fn about_a_quarter_of_seen_sentences_take_a_frame() {
    let (mut n, mut framed) = (0, 0);
    for c in corpora_n(200, &DEFAULT) {
        for p in c
            .sources
            .iter()
            .filter(|s| s.copy_of.is_none())
            .flat_map(|s| &s.phrasings)
        {
            n += 1;
            framed += usize::from(is_shared(&p.template));
        }
    }
    let share = framed as f64 / n as f64;
    assert!((0.20..=0.30).contains(&share), "framed share {share}");
}

#[test]
fn val_and_ood_never_take_a_frame_and_stay_as_they_were() {
    for split in [Split::Val, Split::Ood] {
        let (on, off) = (
            corpora_in(split, 100, &DEFAULT),
            corpora_in(split, 100, &NO_FRAMES),
        );
        for (a, b) in on.iter().zip(&off) {
            assert_eq!(
                format!("{a:?}"),
                format!("{b:?}"),
                "{split:?} {}",
                a.world.world_id
            );
        }
    }
}

/// Everything but the sentences' wording: questions whole, each source's
/// id, title, reliability, facts and false claims.
fn outside_wording(c: &Corpus) -> String {
    let sources: Vec<_> = c
        .sources
        .iter()
        .map(|s| {
            format!(
                "{} {} {} {:?} {:?}",
                s.id, s.title, s.reliability, s.facts, s.false_claims
            )
        })
        .collect();
    format!("{:?}\n{}", c.questions, sources.join("\n"))
}

#[test]
fn frames_change_only_the_wording_of_train_and_test() {
    for split in [Split::Train, Split::Test] {
        let (on, off) = (
            corpora_in(split, 100, &DEFAULT),
            corpora_in(split, 100, &NO_FRAMES),
        );
        for (a, b) in on.iter().zip(&off) {
            assert_eq!(
                outside_wording(a),
                outside_wording(b),
                "{split:?} {}",
                a.world.world_id
            );
        }
    }
}

#[test]
fn a_frame_takes_a_pronoun_only_where_it_reads() {
    // "For it, the founding year is 1432." reads as nothing; "Records put
    // its population at 5210." does. The pronoun grammar decides.
    let never = ["For {s},", "As far as {s} goes,"];
    for pred in Pred::ALL {
        for clause in clauses(pred) {
            let w = Written {
                text: String::new(),
                template: clause.clone(),
            };
            let said = Pronoun::ALL
                .into_iter()
                .filter_map(|p| by_pronoun(&w, p, "1432"))
                .count();
            if never.iter().any(|n| clause.starts_with(n)) {
                assert_eq!(said, 0, "{clause}");
            } else {
                assert!(said > 0, "{clause}");
            }
        }
    }
}

/// A pronoun form's key with the pronoun back as its subject, so it compares
/// with a held-out clause's ("its N" is "the N of {s}").
fn named_key(pred: Pred, form: &str) -> String {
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

#[test]
fn no_pronoun_form_of_a_frame_writes_a_val_or_ood_structure() {
    for (pred, held) in HELD {
        for form in frame_forms(pred) {
            assert_ne!(named_key(pred, &form), held, "{pred:?}: {form}");
        }
    }
}

#[test]
fn a_framed_sentence_repeated_mid_way_loses_its_opening_capital() {
    // A copy repeats a false claim after "According to ...,": "For" must not
    // keep its capital there, or it would read as a name.
    for pred in Pred::ALL {
        for clause in clauses(pred).iter().filter(|c| !c.starts_with('{')) {
            let sentence = clause.replace("{s}", "Varnelle").replace("{o}", "1432");
            let lowered = docta_worldgen::grammar::lower_opening(&sentence);
            assert!(lowered.starts_with(|c: char| c.is_lowercase()), "{lowered}");
        }
    }
}

#[test]
fn the_held_out_keys_still_fit_clauses_rs() {
    // HELD is written by hand (a structure is what no regex states); it must
    // not drift from the clauses it stands for: N stands for one or more words.
    use docta_worldgen::templates::sentence_clauses;
    for (pred, held) in HELD {
        let c = sentence_clauses(pred);
        let fits = |clause: &str| {
            let parts: Vec<&str> = held.split('N').collect();
            let mut rest = clause.to_lowercase();
            parts
                .iter()
                .enumerate()
                .all(|(i, p)| match rest.find(&p.to_lowercase()) {
                    Some(at) if i > 0 || at == 0 => {
                        rest = rest[at + p.len()..].to_string();
                        true
                    }
                    _ => false,
                })
                && (held.ends_with('N') || rest.is_empty())
        };
        assert!(fits(c.val_held) || fits(c.held_out), "{pred:?}: {held}");
    }
}

#[test]
fn a_frame_never_takes_a_pronoun_away() {
    // The pronoun is drawn as without frames; a frame that takes none gives
    // way to one that does, or to the sentence's own clause: every sentence
    // said by pronoun without frames still is with them. Mentions off: a
    // frame moves the mentions' draws, and a mention may block a pronoun.
    let quiet = Options {
        mention_rate: 0.0,
        ..DEFAULT
    };
    let plain = Options {
        frame_weight: 0.0,
        ..quiet
    };
    let (on, off) = (corpora_n(150, &quiet), corpora_n(150, &plain));
    for (a, b) in on.iter().zip(&off) {
        for (s, t) in a.sources.iter().zip(&b.sources) {
            for (p, q) in s.phrasings.iter().zip(&t.phrasings) {
                let by_pronoun = |t: &str| !t.contains("{s}");
                assert!(
                    !by_pronoun(&q.template) || by_pronoun(&p.template),
                    "{} / {}",
                    p.template,
                    q.template
                );
            }
        }
    }
}
