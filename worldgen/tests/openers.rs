//! Openers: words real text opens sentences with that assert nothing
//! checkable ("Still,", "At the time of writing,", "In several accounts,"),
//! so the core meets time words and number words that are not values before
//! real text (vocabulary step 2, issue #141).

mod common;

use common::{DEFAULT, corpora_in, corpora_n};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::openers::{OPENERS, is_opened};
use docta_worldgen::split::Split;

/// The arm's setting: a quarter of the seen sentences of true sources.
const ON: Options = Options {
    opener_weight: 0.25,
    ..DEFAULT
};

#[test]
fn the_default_writes_no_opener() {
    assert_eq!(DEFAULT.opener_weight, 0.0);
}

#[test]
fn the_openers_carry_the_words_they_are_for() {
    let all = OPENERS.join(" ").to_lowercase();
    for word in [
        "then", "now", "still", "once", "again", "time", "other", "today", "two", "several",
        "second", "each", "another",
    ] {
        assert!(
            all.split(|c: char| !c.is_ascii_alphabetic())
                .any(|w| w == word),
            "no opener carries {word:?}"
        );
    }
}

#[test]
fn no_opener_reads_like_a_copy_citing_its_origin() {
    // Confront spots a copy by "According to ...", "As ... reports", "... records that".
    for opener in OPENERS {
        let o = opener.to_lowercase();
        assert!(!o.starts_with("according to"), "{opener}");
        assert!(
            !o.contains("report") && !o.contains("record") && !o.contains(" that"),
            "{opener}"
        );
        assert!(!o.starts_with("as ") || !o.ends_with("s, "), "{opener}");
        assert!(
            opener.ends_with(", "),
            "{opener}: an opener ends on its comma"
        );
    }
}

#[test]
fn no_opener_states_or_orders_a_fact() {
    // Words that would assert agreement or a date order are left out.
    for opener in OPENERS {
        let o = opener.to_lowercase();
        for word in [
            "since", "before", "after", "agree", "dispute", "no ", "all ",
        ] {
            assert!(!o.contains(word), "{opener} says {word:?}");
        }
    }
}

fn opened_share(opts: &Options) -> f64 {
    let (mut n, mut opened) = (0, 0);
    for c in corpora_n(200, opts) {
        for p in c
            .sources
            .iter()
            .filter(|s| s.copy_of.is_none())
            .flat_map(|s| &s.phrasings)
        {
            n += 1;
            opened += usize::from(is_opened(&p.template));
        }
    }
    opened as f64 / n as f64
}

#[test]
fn the_weight_sets_the_share_of_opened_sentences() {
    assert_eq!(opened_share(&DEFAULT), 0.0);
    let s = opened_share(&ON);
    assert!((0.20..=0.30).contains(&s), "opened share {s}");
}

#[test]
fn a_false_claim_is_opened_as_often_as_a_true_sentence() {
    // Otherwise an opener would mark the true side of a contradiction.
    let (mut n, mut opened) = (0, 0);
    for c in corpora_n(400, &ON) {
        // Origins: a false claim of their own, not a copy (ids are renumbered).
        for s in c
            .sources
            .iter()
            .filter(|s| !s.false_claims.is_empty() && s.copy_of.is_none())
        {
            n += 1;
            opened += usize::from(s.phrasings.iter().any(|p| is_opened(&p.template)));
        }
    }
    let share = opened as f64 / n as f64;
    assert!(
        n > 100 && (0.17..=0.33).contains(&share),
        "origins opened {share} of {n}"
    );
}

#[test]
fn a_copy_repeats_its_origin_without_the_opener() {
    for c in corpora_n(400, &ON) {
        for copy in c.sources.iter().filter(|s| s.copy_of.is_some()) {
            let lowered = copy.text.to_lowercase();
            assert!(
                !OPENERS.iter().any(|o| lowered.contains(&o.to_lowercase())),
                "{}",
                copy.text
            );
        }
    }
}

#[test]
fn a_mention_stays_a_part_of_its_opened_sentence() {
    for c in corpora_n(400, &ON) {
        for s in &c.sources {
            for m in s.phrasings.iter().filter_map(|p| p.mention.as_ref()) {
                assert!(s.text.contains(&m.text), "{:?} not in {}", m.text, s.text);
            }
        }
    }
}

#[test]
fn copies_never_take_an_opener() {
    for c in corpora_n(200, &ON) {
        for s in c.sources.iter().filter(|s| s.copy_of.is_some()) {
            assert!(
                !s.phrasings.iter().any(|p| is_opened(&p.template)),
                "{}",
                s.text
            );
        }
    }
}

#[test]
fn an_opened_text_lowers_the_word_it_now_follows_unless_a_name() {
    // On the text, where a mention set before the subject shows.
    for c in corpora_n(200, &ON) {
        for s in c.sources.iter().filter(|s| s.copy_of.is_none()) {
            for sentence in s.text.split_inclusive(". ") {
                let Some(o) = OPENERS.iter().find(|o| sentence.starts_with(*o)) else {
                    continue;
                };
                let next = sentence[o.len()..].split([' ', ',']).next().unwrap_or("");
                let name = c
                    .world
                    .entities
                    .iter()
                    .any(|e| e.name.split(' ').next() == Some(next));
                assert!(
                    name || next.starts_with(|ch: char| !ch.is_uppercase()),
                    "{sentence}"
                );
            }
        }
    }
}

#[test]
fn an_opened_sentence_lowers_the_word_it_now_follows() {
    // "Still, it has 5210 inhabitants.", never "Still, It has"; a name keeps its capital.
    for c in corpora_n(200, &ON) {
        for s in c.sources.iter().filter(|s| s.copy_of.is_none()) {
            for p in s.phrasings.iter().filter(|p| is_opened(&p.template)) {
                let opener = OPENERS
                    .iter()
                    .find(|o| p.template.starts_with(*o))
                    .expect("opened");
                let next = p.template[opener.len()..].split(' ').next().unwrap_or("");
                assert!(
                    !["It", "He", "She", "They", "The", "Records", "In"].contains(&next),
                    "{}",
                    p.template
                );
            }
        }
    }
}

#[test]
fn at_weight_zero_every_split_is_byte_for_byte_what_it_was() {
    let off = Options {
        opener_weight: 0.0,
        ..ON
    };
    for split in [Split::Train, Split::Val, Split::Test, Split::Ood] {
        assert_eq!(
            format!("{:?}", corpora_in(split, 60, &off)),
            format!("{:?}", corpora_in(split, 60, &DEFAULT)),
            "{split:?}"
        );
    }
}

#[test]
fn val_and_ood_never_take_an_opener_and_stay_as_they_were() {
    for split in [Split::Val, Split::Ood] {
        let (on, off) = (
            corpora_in(split, 100, &ON),
            corpora_in(split, 100, &DEFAULT),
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

/// Everything but the sentences' wording.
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
fn openers_change_only_the_wording_of_train_and_test() {
    for split in [Split::Train, Split::Test] {
        let (on, off) = (
            corpora_in(split, 100, &ON),
            corpora_in(split, 100, &DEFAULT),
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
fn the_rules_know_the_openers() {
    let json = docta_worldgen::export::seen_templates_json();
    for opener in OPENERS {
        assert!(
            json.contains(&format!("\"{opener}\"")),
            "{opener} not exported"
        );
    }
}
