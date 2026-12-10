//! Hedges: a word real text sets before a value it gives as near, not exact
//! ("founded in about 1432", "a population of roughly 5210"). The value is
//! still the fact: reading it is this step (vocabulary, issue #142); comparing
//! and confronting near values come with the next one.

mod common;

use common::{DEFAULT, corpora_in, corpora_n, render};
use docta_worldgen::corpus::{Corpus, Options};
use docta_worldgen::hedges::{HEDGES, is_hedged};
use docta_worldgen::model::Obj;
use docta_worldgen::split::Split;

/// The arm's setting: a quarter of the seen sentences giving a number.
const ON: Options = Options {
    hedge_weight: 0.25,
    ..DEFAULT
};

#[test]
fn the_default_writes_no_hedge() {
    assert_eq!(DEFAULT.hedge_weight, 0.0);
}

#[test]
fn no_name_spells_a_hedge_word_when_hedges_are_written() {
    let on = docta_worldgen::corpus::excluded_names(&ON);
    for w in docta_worldgen::hedges::WORDS {
        assert!(on.contains(&w), "{w:?} could be a name");
        assert_eq!(
            format!("{} ", w),
            HEDGES
                .iter()
                .find(|h| h.starts_with(w))
                .copied()
                .unwrap_or("")
        );
    }
    // At 0 the run keeps every world it had.
    assert!(docta_worldgen::corpus::excluded_names(&DEFAULT).is_empty());
}

#[test]
fn no_hedge_word_is_already_a_template_word() {
    // The scorer tells a hedged sentence by its phrasing: a hedge word the
    // templates already write would make that reading ambiguous.
    let mut seen: serde_json::Value =
        serde_json::from_str(&docta_worldgen::export::seen_templates_json()).expect("json");
    seen.as_object_mut().expect("object").remove("hedges");
    let text = seen.to_string().to_lowercase();
    for h in HEDGES {
        let word = h.trim();
        assert!(
            !text
                .split(|c: char| !c.is_ascii_alphabetic())
                .any(|w| w == word),
            "{word:?} written by a template"
        );
    }
}

/// Numeric sentences of true sources and how many are hedged.
fn hedged_share(opts: &Options) -> f64 {
    let (mut n, mut hedged) = (0, 0);
    for c in corpora_n(200, opts) {
        for s in c
            .sources
            .iter()
            .filter(|s| s.copy_of.is_none() && s.false_claims.is_empty())
        {
            for p in &s.phrasings {
                let fact = c.world.facts.iter().find(|f| f.id == p.fact).expect("fact");
                if matches!(fact.obj, Obj::Int(_)) {
                    n += 1;
                    hedged += usize::from(is_hedged(&p.template));
                }
            }
        }
    }
    hedged as f64 / n as f64
}

#[test]
fn the_weight_sets_the_share_of_hedged_values() {
    assert_eq!(hedged_share(&DEFAULT), 0.0);
    let s = hedged_share(&ON);
    assert!((0.20..=0.30).contains(&s), "hedged share {s}");
}

#[test]
fn a_hedge_stands_right_before_the_value_and_only_a_number_takes_one() {
    for c in corpora_n(200, &ON) {
        for s in c.sources.iter().filter(|s| s.copy_of.is_none()) {
            for p in s.phrasings.iter().filter(|p| is_hedged(&p.template)) {
                let lowered = p.template.to_lowercase();
                assert!(
                    HEDGES
                        .iter()
                        .any(|h| lowered.contains(&format!("{h}{{o}}"))),
                    "{}",
                    p.template
                );
                let value = match s.false_claims.first() {
                    Some((_, wrong)) => render(&c, wrong),
                    None => {
                        let fact = c.world.facts.iter().find(|f| f.id == p.fact).expect("fact");
                        assert!(matches!(fact.obj, Obj::Int(_)), "{}", p.template);
                        render(&c, &fact.obj)
                    }
                };
                let text = s.text.to_lowercase();
                assert!(
                    HEDGES.iter().any(|h| text.contains(&format!("{h}{value}"))),
                    "{value} not hedged in {}",
                    s.text
                );
            }
        }
    }
}

#[test]
fn a_hedge_opening_a_sentence_takes_the_capital() {
    for c in corpora_n(200, &ON) {
        for s in &c.sources {
            for p in s.phrasings.iter().filter(|p| is_hedged(&p.template)) {
                if let Some(h) = HEDGES
                    .iter()
                    .find(|h| p.template.to_lowercase().starts_with(*h))
                {
                    assert!(p.template.starts_with(&capitalised(h)), "{}", p.template);
                }
            }
            for sentence in s.text.split(". ") {
                for h in HEDGES {
                    assert!(!sentence.starts_with(h), "{sentence}");
                }
            }
        }
    }
}

fn capitalised(h: &str) -> String {
    let mut c = h.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

#[test]
fn a_false_claim_is_hedged_as_often_as_a_true_value() {
    // Otherwise a hedge would mark one side of a contradiction.
    let (mut n, mut hedged) = (0, 0);
    for c in corpora_n(400, &ON) {
        for s in c.sources.iter().filter(|s| {
            s.copy_of.is_none() && s.false_claims.iter().any(|(_, o)| matches!(o, Obj::Int(_)))
        }) {
            n += 1;
            hedged += usize::from(s.phrasings.iter().any(|p| is_hedged(&p.template)));
        }
    }
    let share = hedged as f64 / n as f64;
    assert!(
        n > 100 && (0.17..=0.33).contains(&share),
        "origins hedged {share} of {n}"
    );
}

#[test]
fn at_weight_zero_every_split_is_byte_for_byte_what_it_was() {
    let off = Options {
        hedge_weight: 0.0,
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
fn val_and_ood_never_take_a_hedge_and_stay_as_they_were() {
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
fn hedges_change_only_the_wording_of_train_and_test() {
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
fn a_mention_stays_a_part_of_its_hedged_sentence() {
    for c in corpora_n(400, &ON) {
        for s in &c.sources {
            for m in s.phrasings.iter().filter_map(|p| p.mention.as_ref()) {
                assert!(s.text.contains(&m.text), "{:?} not in {}", m.text, s.text);
            }
        }
    }
}

#[test]
fn the_rules_know_the_hedges() {
    let json = docta_worldgen::export::seen_templates_json();
    for h in HEDGES {
        assert!(json.contains(&format!("\"{h}\"")), "{h} not exported");
    }
}

#[test]
fn a_hedge_inside_a_sentence_never_keeps_a_capital() {
    // A copy repeats its origin mid-way ("According to X, about 1293 is ..."):
    // a capital there reads as a name.
    let many = Options {
        hedge_weight: 0.5,
        ..ON
    };
    for c in corpora_n(600, &many) {
        for s in &c.sources {
            for h in HEDGES {
                let capital = capitalised(h);
                for (at, _) in s.text.match_indices(&capital) {
                    let before = s.text[..at].trim_end();
                    assert!(before.is_empty() || before.ends_with('.'), "{}", s.text);
                }
            }
        }
    }
}
