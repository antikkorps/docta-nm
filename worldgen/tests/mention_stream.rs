//! Mentions draw from their own random stream: their rate, zero included,
//! moves no other draw of a world (docs/design-sentence-structures.md), so
//! the structures can be measured with mentions off on the same worlds.

mod common;

use common::{DEFAULT, corpora_n};
use docta_worldgen::corpus::{Corpus, Options};

const OFF: Options = Options {
    mention_rate: 0.0,
    ..DEFAULT
};

/// Everything a world draws outside its mentions and the pronouns they
/// block: questions whole, and each source but its sentences' wording.
fn outside_mentions(c: &Corpus) -> String {
    let sources: Vec<_> = c
        .sources
        .iter()
        .map(|s| {
            let facts: Vec<_> = s.phrasings.iter().map(|p| &p.fact).collect();
            format!(
                "{} {} {} {:?} {:?} {:?}",
                s.id, s.title, s.reliability, s.facts, facts, s.false_claims
            )
        })
        .collect();
    format!("{:?}\n{}", c.questions, sources.join("\n"))
}

#[test]
fn the_mention_rate_moves_no_draw_outside_the_mentions() {
    let (on, off) = (corpora_n(150, &DEFAULT), corpora_n(150, &OFF));
    for (a, b) in on.iter().zip(&off) {
        assert_eq!(
            outside_mentions(a),
            outside_mentions(b),
            "{}",
            a.world.world_id
        );
    }
}

#[test]
fn at_rate_zero_no_sentence_holds_a_mention() {
    for c in corpora_n(150, &OFF) {
        assert!(
            c.sources
                .iter()
                .flat_map(|s| &s.phrasings)
                .all(|p| p.mention.is_none())
        );
    }
}
