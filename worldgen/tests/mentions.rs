//! Mentions: a sentence may name a second entity of the world that it states
//! nothing about, so "the asked name is near" or "a link word is present"
//! no longer tells which entity a sentence is about (docs/design-hard-cases.md).

mod common;

use common::{DEFAULT, corpora, corpora_in, corpora_n, fact};
use docta_worldgen::corpus::{Corpus, Phrasing};
use docta_worldgen::mentions::wordings;
use docta_worldgen::model::Obj;
use docta_worldgen::pronouns::Pronoun;
use docta_worldgen::split::{Split, Wording};
use std::collections::BTreeMap;

fn phrasings(c: &Corpus) -> impl Iterator<Item = (&str, &Phrasing)> {
    c.sources
        .iter()
        .filter(|s| s.copy_of.is_none())
        .flat_map(|s| s.phrasings.iter().map(move |p| (s.text.as_str(), p)))
}

/// The entity a mention stands next to: the bridge in a link sentence, the
/// subject otherwise.
fn anchor<'a>(c: &'a Corpus, p: &Phrasing) -> &'a str {
    let f = fact(c, &p.fact);
    match &f.obj {
        Obj::Entity(id) => id,
        Obj::Int(_) => &f.subj,
    }
}

#[test]
fn a_mention_names_an_entity_of_its_anchors_kind_never_the_sentences_own() {
    for c in corpora(&DEFAULT) {
        for (text, p) in phrasings(&c) {
            let Some(m) = &p.mention else { continue };
            let f = fact(&c, &p.fact);
            let kind = |id: &str| c.world.entity(id).expect("entity").kind;
            assert_ne!(m.entity, f.subj, "{text}");
            assert_ne!(Obj::Entity(m.entity.clone()), f.obj, "{text}");
            assert_eq!(kind(&m.entity), kind(anchor(&c, p)), "{text}");
            let name = &c.world.entity(&m.entity).expect("entity").name;
            assert!(
                m.text.contains(name.as_str()) && text.contains(&m.text),
                "{text}"
            );
        }
    }
}

#[test]
fn about_one_sentence_in_three_holds_a_mention_half_of_them_before_the_name() {
    let (mut n, mut with, mut before) = (0, 0, 0);
    for c in corpora(&DEFAULT) {
        for (_, p) in phrasings(&c) {
            n += 1;
            if let Some(m) = &p.mention {
                with += 1;
                before += usize::from(m.before);
            }
        }
    }
    let share = with as f64 / n as f64;
    let ahead = before as f64 / with as f64;
    assert!((0.25..=0.37).contains(&share), "mention share {share}");
    assert!((0.40..=0.60).contains(&ahead), "before share {ahead}");
}

#[test]
fn a_pronoun_never_follows_a_mention_it_could_stand_for() {
    // The pronoun's antecedent must stay the subject just named: after
    // "Varnelle, often confused with Brask, ...", "it" could be either city,
    // but after "Orlan Teste lives in Varnelle, often confused with Brask",
    // "he" is still Orlan Teste. Such pronouns must keep happening.
    let (mut after_other, mut checked) = (0, 0);
    for c in corpora(&DEFAULT) {
        let pronoun = |id: &str| Pronoun::of(c.world.seed, c.world.entity(id).expect("entity"));
        for s in c.sources.iter().filter(|s| s.copy_of.is_none()) {
            for pair in s.phrasings.windows(2) {
                let Some(m) = &pair[0].mention else { continue };
                let subject = &fact(&c, &pair[1].fact).subj;
                let by_pronoun = !pair[1].template.contains("{s}");
                if pronoun(&m.entity) == pronoun(subject) {
                    assert!(!by_pronoun, "{}", s.text);
                } else {
                    checked += 1;
                    after_other += usize::from(by_pronoun);
                }
            }
        }
    }
    assert!(after_other * 10 >= checked, "{after_other} of {checked}");
}

#[test]
fn each_split_writes_only_its_own_mention_wordings() {
    let splits = [
        (Split::Train, Wording::Seen),
        (Split::Test, Wording::Seen),
        (Split::Val, Wording::ValHeld),
        (Split::Ood, Wording::OodHeld),
    ];
    for (split, wording) in splits {
        let own = wordings(wording);
        for c in corpora_in(split, 100, &DEFAULT) {
            for (text, p) in phrasings(&c) {
                let Some(m) = &p.mention else { continue };
                let pool = if m.before { own.before } else { own.after };
                let opens = |w: &&str| {
                    m.text
                        .to_lowercase()
                        .starts_with(w.split("{m}").next().unwrap())
                };
                assert!(pool.iter().any(opens), "{split:?}: {text}");
            }
        }
    }
}

#[test]
fn the_three_wording_sets_share_no_word_but_the_glue() {
    // A held-out wording must be new to a core trained on the seen ones.
    let words = |w: Wording| -> std::collections::BTreeSet<String> {
        let set = wordings(w);
        set.before
            .iter()
            .chain(set.after)
            .flat_map(|t| t.split(|ch: char| !ch.is_ascii_alphabetic()))
            .filter(|x| x.len() > 3 && *x != "with")
            .map(str::to_lowercase)
            .collect()
    };
    let (seen, val, ood) = (
        words(Wording::Seen),
        words(Wording::ValHeld),
        words(Wording::OodHeld),
    );
    assert!(seen.is_disjoint(&val) && seen.is_disjoint(&ood) && val.is_disjoint(&ood));
}

#[test]
fn mentions_are_as_common_around_unanswerable_questions_as_answerable_ones() {
    // Drawn per sentence whatever is withheld or asked: were they rarer next
    // to a withheld fact, in any shape, their count would give abstention away.
    let mut by: BTreeMap<(&str, bool), (f64, usize)> = BTreeMap::new();
    for c in corpora(&DEFAULT) {
        for q in &c.questions {
            let Some(share) = mention_share(&c, &q.text) else {
                continue;
            };
            let cell = by
                .entry((q.shape.as_str(), q.answer.is_some()))
                .or_default();
            *cell = (cell.0 + share, cell.1 + 1);
        }
    }
    for shape in ["retrieve", "chain", "compare"] {
        let mean = |answerable| by.get(&(shape, answerable)).map(|(s, n)| s / *n as f64);
        let (no, yes) = (
            mean(false).expect("unanswerable"),
            mean(true).expect("answerable"),
        );
        assert!(
            (no - yes).abs() < 0.05,
            "{shape}: unanswerable {no:.3}, answerable {yes:.3}"
        );
    }
}

/// Share of the sentences about the entities a question names that hold a
/// mention.
fn mention_share(c: &Corpus, question: &str) -> Option<f64> {
    let named: Vec<&str> = c
        .world
        .entities
        .iter()
        .filter(|e| question.contains(&e.name))
        .map(|e| e.id.as_str())
        .collect();
    let about: Vec<&Phrasing> = phrasings(c)
        .map(|(_, p)| p)
        .filter(|p| named.contains(&fact(c, &p.fact).subj.as_str()))
        .collect();
    let with = about.iter().filter(|p| p.mention.is_some()).count();
    (!about.is_empty()).then(|| with as f64 / about.len() as f64)
}

#[test]
fn false_claims_carry_mentions_as_often_as_true_sentences() {
    // Otherwise "the sentence with a mention is the true one" would settle a
    // contradiction without reading. 1,000 worlds: 200 hold only about 100
    // false claims, too few for the bound (0.230 on one draw). A small gap
    // is real and older than the mentions' own stream: on three samples of
    // 1,000, false claims 0.30-0.31 against 0.33 (-0.023 to -0.025; -0.025
    // to -0.066 before it), likely because a false claim's mention may not
    // name its true object either, leaving fewer entities to name.
    let (mut lies, mut lies_with, mut true_n, mut true_with) = (0, 0, 0, 0);
    for c in corpora_n(1000, &DEFAULT) {
        for s in c.sources.iter().filter(|s| s.copy_of.is_none()) {
            for p in &s.phrasings {
                let with = usize::from(p.mention.is_some());
                if s.false_claims.iter().any(|(f, _)| f == &p.fact) {
                    (lies, lies_with) = (lies + 1, lies_with + with);
                } else {
                    (true_n, true_with) = (true_n + 1, true_with + with);
                }
            }
        }
    }
    let (l, t) = (
        lies_with as f64 / lies as f64,
        true_with as f64 / true_n as f64,
    );
    assert!(
        (l - t).abs() < 0.08,
        "false claims {l:.3} ({lies}), true {t:.3}"
    );
}

#[test]
fn a_mention_may_follow_a_pronoun() {
    // "It, often confused with Brask, was founded in 1432.": the only name in
    // the sentence is the one it says nothing about.
    let pronouns = ["He", "She", "They", "It", "he", "she", "they", "it"];
    let mut after_pronoun = 0;
    for c in corpora(&DEFAULT) {
        for (text, p) in phrasings(&c) {
            let Some(m) = &p.mention else { continue };
            if p.template.contains("{s}") || matches!(fact(&c, &p.fact).obj, Obj::Entity(_)) {
                continue;
            }
            let at = text.find(&m.text).expect("inserted text");
            let word = text[..at].rsplit(' ').next().unwrap_or("");
            assert!(!m.before && pronouns.contains(&word), "{text}");
            after_pronoun += 1;
        }
    }
    // Possessive pronouns ("Its population") take no aside, so fewer than a
    // third of pronoun sentences hold one; what matters is that some do.
    assert!(
        after_pronoun > 20,
        "{after_pronoun} mentions after a pronoun"
    );
}
