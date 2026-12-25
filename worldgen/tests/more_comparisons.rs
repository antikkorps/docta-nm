//! A comparison asked in three sentences is known by its sentences: on val's
//! fourth wording a Read core read the first option named whichever was
//! asked, or another number about the asked one
//! (experiments/comparison-wordings, 2026-12-19). Here, what the step
//! writes: three more wordings per compared predicate, on half of train's
//! and test's comparisons, answerable or not. Whether val's own holds is
//! measured on val.

mod common;

use common::fits::{fits_loose, skeleton};
use common::{DEFAULT, corpora_in};
use docta_worldgen::corpus::{Corpus, Options, Primitive, Question};
use docta_worldgen::model::Pred;
use docta_worldgen::more_comparisons::forms;
use docta_worldgen::split::Split;
use docta_worldgen::templates::comparison_phrasings;

/// The loop of record's steps, and this one.
const RECIPE: Options = Options {
    mention_rate: 0.0,
    common_weight: 0.25,
    opener_weight: 0.25,
    hedge_weight: 0.25,
    joined_weight: 0.25,
    verbal_weight: 0.25,
    date_weight: 0.5,
    what_weight: 0.5,
    part_weight: 0.5,
    question_weight: 0.5,
    comparison_weight: 0.5,
    ..DEFAULT
};

/// The same without the step.
const BEFORE: Options = Options {
    comparison_weight: 0.0,
    ..RECIPE
};

/// The step's wordings, written out: a typo in the code must not pass by
/// being read back from the code.
#[rustfmt::skip]
const FORMS: [(Pred, [&str; 3]); 6] = [
    (Pred::FoundedIn, [
        "I wonder whether {s} or {o} was founded earlier: which one?",
        "My question concerns {s} or {o}: which one was founded earlier?",
        "One was founded earlier, {s} or {o}: which?",
    ]),
    (Pred::Population, [
        "I wonder whether {s} or {o} has the larger population: which one?",
        "My question concerns {s} or {o}: which one has the larger population?",
        "One has the larger population, {s} or {o}: which?",
    ]),
    (Pred::BornIn, [
        "I wonder whether {s} or {o} was born earlier: which one?",
        "My question concerns {s} or {o}: which one was born earlier?",
        "One was born earlier, {s} or {o}: who?",
    ]),
    (Pred::Elevation, [
        "I wonder whether {s} or {o} lies higher: which one?",
        "My question concerns {s} or {o}: which one lies higher?",
        "One lies higher, {s} or {o}: which?",
    ]),
    (Pred::Members, [
        "I wonder whether {s} or {o} has more members: which one?",
        "My question concerns {s} or {o}: which one has more members?",
        "One has more members, {s} or {o}: which?",
    ]),
    (Pred::Height, [
        "I wonder whether {s} or {o} is taller: which one?",
        "My question concerns {s} or {o}: which one is taller?",
        "One is taller, {s} or {o}: who?",
    ]),
];

fn added(q: &Question) -> Option<Pred> {
    FORMS
        .iter()
        .find(|(_, three)| three.contains(&q.template.as_str()))
        .map(|(pred, _)| *pred)
}

fn comparisons(corpora: &[Corpus]) -> Vec<(&Corpus, &Question)> {
    corpora
        .iter()
        .flat_map(|c| c.questions.iter().map(move |q| (c, q)))
        .filter(|(_, q)| q.shape == Primitive::Compare)
        .collect()
}

fn compared(c: &Corpus, q: &Question) -> Pred {
    common::fact(c, q.support.last().expect("a question rests on facts")).pred
}

#[test]
fn the_wordings_are_the_ones_written_here() {
    for pred in Pred::ALL {
        let written = FORMS.iter().find(|(p, _)| *p == pred).map(|(_, t)| t);
        assert_eq!(forms(pred), written, "{pred:?}");
        assert_eq!(written.is_some(), comparison_phrasings(pred).is_some());
    }
}

/// A wording is no other comparison, seen, val's or ood's.
#[test]
fn a_wording_is_no_other_comparison() {
    let all: Vec<&str> = FORMS.iter().flat_map(|(_, three)| *three).collect();
    for (i, text) in all.iter().enumerate() {
        assert!(!all[..i].contains(text), "{text} twice");
        assert!(text.ends_with('?'), "{text}");
        for (pred, _) in FORMS {
            let c = comparison_phrasings(pred).expect("compared");
            assert!(!c.seen.contains(text) && *text != c.held_out && *text != c.val_held);
        }
    }
}

/// The rules read a question by the templates it fits, names being any
/// words: an added wording that fitted a seen comparison ("My question
/// concerns A or B: which ...?" fits "{s} or {o}: which ...?") would be read
/// with part of its words as a name.
#[test]
fn no_wording_fits_another_comparison() {
    let others: Vec<&str> = FORMS
        .iter()
        .flat_map(|(pred, _)| {
            let c = comparison_phrasings(*pred).expect("compared");
            c.seen.iter().copied().chain([c.val_held, c.held_out])
        })
        .collect();
    for (_, three) in FORMS {
        for form in three {
            let text = form.replace("{s}", "Varnelle").replace("{o}", "Brask");
            assert!(!others.iter().any(|t| fits_loose(t, &text)), "{form}");
        }
    }
}

/// The words before the first name: where the names sit, for a core that
/// reads places.
fn lead(template: &str) -> usize {
    let (before, _) = template.split_once("{s}").expect("a first name");
    before.split_whitespace().count()
}

/// A wording from its first name on: what stands between the names and the
/// option Read is asked about.
fn tail(template: &str) -> &str {
    &template[template.find("{s}").expect("a first name")..]
}

/// val and ood must stay wordings train never showed: in structure, in the
/// place of the names from the start (val's has one word before them, ood's
/// two), and in how the sentence ends after them. A wording that taught
/// val's places would make val's score say nothing of the rest.
#[test]
fn no_wording_takes_a_held_structure_its_places_or_its_end() {
    for (pred, three) in FORMS {
        let c = comparison_phrasings(pred).expect("compared");
        for held in [c.val_held, c.held_out] {
            assert!(lead(held) <= 2, "{held}");
            for text in three {
                assert_ne!(skeleton(text), skeleton(held), "{text}");
                assert_ne!(skeleton(tail(text)), skeleton(tail(held)), "{text}");
                assert!(lead(text) >= 3, "{text}");
            }
        }
    }
}

/// What is compared is written as the seen wordings write it, word for
/// word: the search reads the question and does not stem, so "lie" for
/// "lies" would find other excerpts for one wording alone.
#[test]
fn every_wording_keeps_the_seen_words_of_what_is_compared() {
    for (pred, three) in FORMS {
        let seen = comparison_phrasings(pred).expect("compared").seen[1];
        let (_, clause) = seen
            .split_once("which ")
            .or(seen.split_once("who "))
            .expect("asked");
        let clause = clause.trim_end_matches('?');
        for text in three {
            assert!(text.contains(clause), "{text} lacks {clause:?}");
        }
    }
}

/// The rules know a comparison by "{s} or {o}" (the orchestrator's
/// `compared`): a wording that parted the names would be read as a one-hop
/// question by the loop and by the builder of Evaluate's examples.
#[test]
fn every_wording_keeps_the_two_names_around_or() {
    for (_, three) in FORMS {
        for text in three {
            assert_eq!(text.matches("{s} or {o}").count(), 1, "{text}");
            assert_eq!(text.matches('{').count(), 2, "{text}");
        }
    }
}

/// The search reads the question's own words, weighs the rare ones most and
/// keeps few excerpts: a word the sources write too pulls in other excerpts.
/// "Now, is it {s} or {o} that ..., would you say?" gave Read its two
/// examples 20 to 46 points less often than a seen wording. Outside what is
/// compared and "or", an added wording writes no word a source writes.
#[test]
fn no_wording_adds_a_word_the_sources_write() {
    let mut seen: serde_json::Value =
        serde_json::from_str(&docta_worldgen::export::seen_templates_json()).expect("JSON");
    let all = seen.as_object_mut().expect("an object");
    for asked in [
        "questions",
        "more_questions",
        "comparisons",
        "more_comparisons",
    ] {
        all.remove(asked).expect("a list of questions");
    }
    all.remove("chain_links")
        .expect("links: written by questions only");
    all.remove("date_part_questions").expect("questions");
    // The forms that ask what is denied: questions too. The sentences that
    // deny stay: a source writes them.
    all.remove("negated_questions").expect("questions");
    // A question's leads and closes: said by questions only.
    for form in ["question_leads", "question_closes"] {
        all.remove(form).expect("forms");
    }
    // "The one the ...": the loop of record writes no mention
    // (--mention-rate 0); a recipe that did would have "one" to weigh.
    all.remove("mentions").expect("mentions");
    let sources = seen.to_string().to_lowercase();
    let written: std::collections::BTreeSet<&str> =
        sources.split(|c: char| !c.is_ascii_alphabetic()).collect();
    assert!(
        written.contains("is") && written.contains("that"),
        "the sources' words"
    );
    for (pred, three) in FORMS {
        let seen = comparison_phrasings(pred).expect("compared").seen[0].to_lowercase();
        for form in three {
            let lowered = form.to_lowercase();
            for word in lowered.split(|c: char| !c.is_ascii_alphabetic()) {
                let own = !seen
                    .split(|c: char| !c.is_ascii_alphabetic())
                    .any(|w| w == word);
                assert!(!own || !written.contains(word), "{form}: {word:?}");
            }
        }
    }
}

/// The rules read the added wordings from the export, under a key of
/// their own: the seen three stay the list the question builders draw from.
#[test]
fn the_export_holds_every_wording_under_its_own_key() {
    let json: serde_json::Value =
        serde_json::from_str(&docta_worldgen::export::seen_templates_json()).expect("JSON");
    for (pred, three) in FORMS {
        let key = pred.as_str();
        assert_eq!(json["more_comparisons"][key], serde_json::json!(three));
        assert_eq!(
            json["comparisons"][key].as_array().expect("a list").len(),
            3
        );
    }
}

/// Half of the comparisons take a wording, with or without an answer, the
/// three about as often as each other, each for its own predicate.
#[test]
fn half_of_the_comparisons_take_a_wording_of_their_predicate() {
    let corpora = corpora_in(Split::Train, 1500, &RECIPE);
    let all = comparisons(&corpora);
    assert!(all.len() > 1500, "{} comparisons", all.len());
    for answerable in [true, false] {
        let mine: Vec<_> = all
            .iter()
            .filter(|(_, q)| q.answer.is_some() == answerable)
            .collect();
        let took = mine.iter().filter(|(_, q)| added(q).is_some()).count();
        let share = took as f64 / mine.len() as f64;
        assert!((0.44..0.56).contains(&share), "{share} of {}", mine.len());
    }
    let mut counts = std::collections::BTreeMap::new();
    for (c, q) in &all {
        if let Some(pred) = added(q) {
            assert_eq!(pred, compared(c, q), "{}", q.text);
            *counts.entry(q.template.clone()).or_insert(0usize) += 1;
        }
    }
    assert_eq!(counts.len(), 18, "{counts:?}");
    // Within a predicate: guilds are few, so their comparisons are too.
    for (_, three) in FORMS {
        let of = three.map(|text| counts[text]);
        let (low, high) = (of.iter().min().unwrap(), of.iter().max().unwrap());
        // A third each: within a quarter of it where there are enough.
        let third = of.iter().sum::<usize>() / 3;
        let near = third < 60 || (*low * 4 >= third * 3 && *high * 4 <= third * 5);
        assert!(*low >= 15 && near, "{three:?}: {of:?}");
    }
}

#[test]
fn at_weight_one_every_seen_comparison_takes_a_wording() {
    let all = Options {
        comparison_weight: 1.0,
        ..RECIPE
    };
    for split in [Split::Train, Split::Test] {
        let corpora = corpora_in(split, 400, &all);
        let questions = comparisons(&corpora);
        assert!(questions.len() > 400, "{} comparisons", questions.len());
        for (_, q) in questions {
            assert!(added(q).is_some(), "{}", q.text);
        }
    }
}

/// Only the wording moves, in train and in test: the two names in the same
/// order, the same answer and facts, the same world and sources, and every
/// other question as it was.
#[test]
fn a_wording_compares_the_same_two_in_the_same_order() {
    for split in [Split::Train, Split::Test] {
        let moved = reworded(split);
        assert!(
            moved > 300,
            "{moved} comparisons took a wording in {split:?}"
        );
    }
}

/// How many comparisons of `split` the step rewords, checking each.
fn reworded(split: Split) -> usize {
    let (with, without) = (
        corpora_in(split, 600, &RECIPE),
        corpora_in(split, 600, &BEFORE),
    );
    let mut moved = 0;
    for (a, b) in with.iter().zip(&without) {
        assert_eq!(a.world, b.world);
        assert_eq!(
            a.sources, b.sources,
            "sources moved in {}",
            a.world.world_id
        );
        assert_eq!(a.questions.len(), b.questions.len());
        for (qa, qb) in a.questions.iter().zip(&b.questions) {
            let same_but_text = Question {
                text: qb.text.clone(),
                template: qb.template.clone(),
                ..qa.clone()
            };
            assert_eq!(&same_but_text, qb, "more than the wording moved");
            if qa.text != qb.text {
                moved += 1;
                assert!(added(qa).is_some(), "{} became {}", qb.text, qa.text);
                assert_eq!(names(qa), names(qb), "{} became {}", qb.text, qa.text);
            }
        }
    }
    moved
}

/// The two names a comparison shows, in the order it shows them: what is
/// left of the text once the template's own words are taken out.
fn names(q: &Question) -> (String, String) {
    let (head, rest) = q.template.split_once("{s}").expect("a first name");
    let (mid, tail) = rest.split_once("{o}").expect("a second name");
    let inner = &q.text[head.len()..q.text.len() - tail.len()];
    let (s, o) = inner.split_once(mid).expect("the words between the names");
    (s.to_string(), o.to_string())
}

#[test]
fn val_and_ood_do_not_move() {
    for split in [Split::Val, Split::Ood] {
        let (with, without) = (
            corpora_in(split, 200, &RECIPE),
            corpora_in(split, 200, &BEFORE),
        );
        for (a, b) in with.iter().zip(&without) {
            assert_eq!(a.sources, b.sources);
            assert_eq!(a.questions, b.questions);
        }
    }
}
