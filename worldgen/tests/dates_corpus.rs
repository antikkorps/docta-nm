//! Full dates (vocabulary step 6): real text writes a year inside a date
//! ("on December 9, 1966"), and cores that only met the year alone copy the
//! day (experiments/real-unit). The fact stays the year; month and day are
//! decor. Here, what the worlds write; the forms themselves are
//! tests/dates_forms.rs, the odds on each side of a contradiction
//! tests/dates_traps.rs, and "weight 0 moves no byte" is
//! tests/determinism.rs's GOLDEN_STEPS.

mod common;

use common::{DEFAULT, corpora_in, render};
use docta_worldgen::corpus::{Corpus, Options, Phrasing, Source};
use docta_worldgen::dates::{MONTHS, forms_of, is_dated};
use docta_worldgen::model::Pred;
use docta_worldgen::split::{Split, Wording};

/// The step's setting: half of the sentences that can take a date.
const ON: Options = Options {
    date_weight: 0.5,
    ..DEFAULT
};

/// The loop of record's steps with it, hedges included.
const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    verbal_weight: 0.25,
    ..ON
};

/// Every sentence a source writes itself, with its source and corpus.
fn phrasings(corpora: &[Corpus]) -> impl Iterator<Item = (&Corpus, &Source, &Phrasing)> {
    corpora.iter().flat_map(|c| {
        let own = c.sources.iter().filter(|s| s.copy_of.is_none());
        own.flat_map(move |s| s.phrasings.iter().map(move |p| (c, s, p)))
    })
}

fn month_in(text: &str) -> bool {
    MONTHS.iter().any(|m| text.contains(m))
}

#[test]
fn the_default_writes_no_date() {
    assert_eq!(DEFAULT.date_weight, 0.0);
    for split in [Split::Train, Split::Val, Split::Ood] {
        let corpora = corpora_in(split, 100, &DEFAULT);
        assert!(phrasings(&corpora).all(|(_, s, p)| !is_dated(&p.template) && !month_in(&s.text)));
    }
}

#[test]
fn a_date_is_written_for_a_year_only_and_keeps_it() {
    let corpora = corpora_in(Split::Train, 200, &ON);
    let mut dated = 0;
    for (c, s, p) in phrasings(&corpora).filter(|(_, _, p)| is_dated(&p.template)) {
        let fact = common::fact(c, &p.fact);
        assert!(
            matches!(fact.pred, Pred::FoundedIn | Pred::BornIn),
            "{}",
            s.text
        );
        // A false origin states its own year; a true source the fact's.
        let year = match s.false_claims.first() {
            Some((_, wrong)) => render(c, wrong),
            None => render(c, &fact.obj),
        };
        assert!(s.text.contains(&year) && month_in(&s.text), "{}", s.text);
        dated += 1;
    }
    assert!(dated > 200, "{dated} dated sentences");
}

/// The numbers of one or two digits a text holds.
fn small_numbers(text: &str) -> Vec<u32> {
    text.split(|c: char| !c.is_ascii_digit())
        .filter(|n| !n.is_empty() && n.len() <= 2)
        .filter_map(|n| n.parse().ok())
        .collect()
}

fn numbers_of(c: &Corpus) -> Vec<u32> {
    c.sources
        .iter()
        .flat_map(|s| small_numbers(&s.text))
        .collect()
}

/// `a` without one of `b`'s for each: what dates added to a world's texts.
fn added(mut a: Vec<u32>, b: &[u32]) -> Vec<u32> {
    for n in b {
        if let Some(at) = a.iter().position(|x| x == n) {
            a.swap_remove(at);
        }
    }
    a
}

#[test]
fn the_day_is_a_day_and_never_near_a_number_the_world_states() {
    // The same worlds without dates say which small numbers are values: a
    // day equal to one shows as one occurrence more.
    let (on, off) = (
        corpora_in(Split::Train, 800, &ON),
        corpora_in(Split::Train, 800, &DEFAULT),
    );
    let (mut days, mut small) = (0, 0);
    for (a, b) in on.iter().zip(&off) {
        let stated: Vec<i64> = a
            .world
            .facts
            .iter()
            .filter_map(|f| f.obj.as_int())
            .collect();
        small += usize::from(stated.iter().any(|v| *v <= 33));
        for d in added(numbers_of(a), &numbers_of(b)) {
            let near = |v: &i64| (i64::from(d) - v).abs() <= docta_worldgen::liars::reach(*v);
            assert!((1..=28).contains(&d), "{d} in {}", a.world.world_id);
            assert!(!stated.iter().any(near), "day {d} in {}", a.world.world_id);
            days += 1;
        }
    }
    assert!(
        days > 600 && small > 20,
        "{days} days, {small} worlds with a small value"
    );
}

#[test]
fn a_day_is_said_on_and_a_month_alone_in() {
    let corpora = corpora_in(Split::Train, 200, &ON);
    for (_, _, p) in phrasings(&corpora).filter(|(_, _, p)| is_dated(&p.template)) {
        // Lowercased, so `{D}` reads `{d}`: a day either way.
        let t = p.template.to_lowercase();
        if t.contains("{d}") {
            assert!(
                !t.contains("in {m}") && !t.contains("in {d}") && !t.contains("in the {d}"),
                "{t}"
            );
        } else {
            assert!(!t.contains("on {m}"), "{t}");
        }
    }
}

/// The date form `template` writes and the word before it.
fn date_of(template: &str) -> (&'static str, &'static str) {
    let every = [Wording::Seen, Wording::ValHeld, Wording::OodHeld];
    let words = ["in ", "on ", "since ", "to ", "In ", "On "];
    let all = every.into_iter().flat_map(forms_of).copied();
    all.flat_map(|f| words.iter().map(move |w| (*w, f)))
        .find(|(w, f)| template.contains(&format!("{w}{}", f.replace("{y}", "{o}"))))
        .unwrap_or_else(|| panic!("no date in {template}"))
}

fn ordinal(d: u8) -> String {
    let suffix = match (d % 10, d % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{d}{suffix}")
}

#[test]
fn the_text_says_what_its_template_says() {
    // Text and template are written apart: the word before the date, the
    // form and the ordinal must be the same in both.
    let corpora = corpora_in(Split::Train, 150, &ON);
    for (_, s, p) in phrasings(&corpora).filter(|(_, _, p)| is_dated(&p.template)) {
        let (word, form) = date_of(&p.template);
        let said = |m: &str, d: u8| {
            let date = form.replace("{m}", m).replace("{d}", &d.to_string());
            format!(
                "{word}{} ",
                date.replace("{D}", &ordinal(d)).replace("{y}", "")
            )
        };
        let found = MONTHS
            .iter()
            .any(|m| (1..=28).any(|d| s.text.contains(said(m, d).trim_end())));
        assert!(found, "{} / {}", p.template, s.text);
    }
}

fn share(split: Split, opts: &Options) -> f64 {
    let corpora = corpora_in(split, 200, opts);
    let years = |p: &&Phrasing, c: &Corpus| {
        matches!(
            common::fact(c, &p.fact).pred,
            Pred::FoundedIn | Pred::BornIn
        )
    };
    let (mut n, mut dated) = (0, 0);
    for (_, _, p) in phrasings(&corpora).filter(|(c, _, p)| years(p, c)) {
        n += 1;
        dated += usize::from(is_dated(&p.template));
    }
    dated as f64 / n as f64
}

fn written(split: Split) -> Vec<String> {
    let corpora = corpora_in(split, 200, &RECIPE);
    let dated = phrasings(&corpora).filter(|(_, _, p)| is_dated(&p.template));
    dated.map(|(_, _, p)| p.template.clone()).collect()
}

#[test]
fn the_weight_sets_the_share_of_year_sentences_with_a_date() {
    // Half of those a date fits (a year after "in", "since" or "to"): most
    // of train's own clauses but no frame; in val the births' clause alone,
    // in ood nearly every one. Narrow bands: half the weight falls out.
    let bands = [
        (Split::Train, 0.33, 0.39),
        (Split::Val, 0.22, 0.28),
        (Split::Ood, 0.43, 0.50),
    ];
    let got: Vec<_> = bands
        .map(|(split, ..)| share(split, &ON))
        .into_iter()
        .collect();
    for ((split, low, high), s) in bands.into_iter().zip(&got) {
        assert!(
            (low..=high).contains(s),
            "{split:?} share {s:.3} (all: {got:.3?})"
        );
    }
}

#[test]
fn each_split_writes_every_form_of_its_own_and_none_of_another() {
    let of = [
        (Split::Train, Wording::Seen),
        (Split::Test, Wording::Seen),
        (Split::Val, Wording::ValHeld),
        (Split::Ood, Wording::OodHeld),
    ];
    for (split, wording) in of {
        let mut written: Vec<&str> = written(split).iter().map(|t| date_of(t).1).collect();
        written.sort_unstable();
        written.dedup();
        let mut expected = own(wording).to_vec();
        expected.sort_unstable();
        assert_eq!(written, expected, "{split:?}");
    }
}

#[test]
fn a_sentence_may_open_on_its_date() {
    // "In 1432, ..." dated: "On March the 29th, 1432, ...".
    let corpora = corpora_in(Split::Ood, 300, &ON);
    let opens = |s: &&Source| s.text.starts_with("On ") || s.text.contains(". On ");
    let n = corpora
        .iter()
        .flat_map(|c| &c.sources)
        .filter(opens)
        .count();
    assert!(n > 20, "{n} sentences open on a date");
}

/// What each wording writes, said here and not read from the code: the
/// seal is checked against these, so moving a form across is seen.
const SEEN: [&str; 5] = [
    "{m} {d}, {y}",
    "{d} {m} {y}",
    "{m} {y}",
    "{m} {D}, {y}",
    "the {D} of {m} {y}",
];
const VAL: [&str; 2] = ["{m} of {y}", "{D} {m} {y}"];
const OOD: [&str; 2] = ["{d} {m}, {y}", "{m} the {D}, {y}"];

fn own(wording: Wording) -> &'static [&'static str] {
    match wording {
        Wording::Seen => &SEEN,
        Wording::ValHeld => &VAL,
        Wording::OodHeld => &OOD,
    }
}

#[test]
fn a_hedged_year_takes_no_date() {
    // "about March 9, 1966" would hedge the day: a hedge keeps its sentence.
    let corpora = corpora_in(Split::Train, 300, &RECIPE);
    for (_, _, p) in phrasings(&corpora).filter(|(_, _, p)| is_dated(&p.template)) {
        assert!(
            !docta_worldgen::hedges::is_hedged(&p.template),
            "{}",
            p.template
        );
    }
}

#[test]
fn no_name_spells_a_month() {
    for c in corpora_in(Split::Train, 300, &ON) {
        for e in &c.world.entities {
            assert!(
                e.name.split(' ').all(|w| !MONTHS.contains(&w)),
                "{}",
                e.name
            );
        }
    }
}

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
fn dates_change_only_the_wording_in_every_split() {
    // Same names too: a world that would have drawn a month as a name is the
    // only one allowed to differ, and none of these does.
    for split in [Split::Train, Split::Val, Split::Test, Split::Ood] {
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
fn an_ordinal_day_is_written_as_english_says_it() {
    let corpora = corpora_in(Split::Train, 300, &ON);
    let sources = corpora.iter().flat_map(|c| &c.sources);
    let texts: String = sources.map(|s| s.text.as_str()).collect();
    for said in [
        "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "23rd",
    ] {
        assert!(texts.contains(&format!(" {said}")), "no {said}");
    }
    for wrong in ["1th", "2th", "3th", "11st", "12nd", "13rd", "21th"] {
        assert!(!texts.contains(&format!(" {wrong}")), "{wrong}");
    }
}
