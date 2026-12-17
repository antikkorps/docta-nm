//! Chain links read in several seen wordings, none shaped like a held-out one
//! (experiments/link-wordings): with one seen string per link, a core learns
//! the string, not the relation, and chains fall from 77 % on test to 20 % on
//! val.

use docta_worldgen::model::Pred;
use docta_worldgen::templates::{Phrasings, link_phrasings};

const LINKS: [Pred; 3] = [Pred::BasedIn, Pred::LivesIn, Pred::MemberOf];

// Words every link shares whatever its shape: a held-out phrasing may use them.
const FRAME: [&str; 10] = [
    "the", "city", "guild", "that", "in", "of", "to", "a", "its", "is",
];

fn link(pred: Pred) -> Phrasings {
    link_phrasings(pred).expect("a link")
}

fn content(phrasing: &str) -> Vec<&str> {
    phrasing
        .split_whitespace()
        .filter(|w| *w != "{s}" && !FRAME.contains(w))
        .collect()
}

#[test]
fn every_link_reads_in_six_seen_wordings() {
    for pred in LINKS {
        assert_eq!(link(pred).seen.len(), 6, "{pred:?}");
    }
}

#[test]
fn a_seen_link_names_its_subject_right_after_a_relative_word() {
    // ood's shape drops the relative word ("the city {s} resides in"); val's
    // puts the subject after a verb ("the city that is home to {s}").
    for pred in LINKS {
        for seen in link(pred).seen {
            let ok = ["where {s}", "which {s}", "that {s}"]
                .iter()
                .any(|w| seen.contains(w));
            assert!(ok, "{pred:?}: {seen}");
        }
    }
}

#[test]
fn a_seen_link_borrows_no_content_word_of_its_held_out_ones() {
    for pred in LINKS {
        let p = link(pred);
        let held: Vec<&str> = [p.held_out, p.val_held]
            .iter()
            .flat_map(|h| content(h))
            .collect();
        for seen in p.seen {
            let shared: Vec<&str> = content(seen)
                .into_iter()
                .filter(|w| held.contains(w))
                .collect();
            assert!(shared.is_empty(), "{pred:?}: {seen} shares {shared:?}");
        }
    }
}

#[test]
fn seen_links_are_drawn_and_held_out_ones_draw_nothing() {
    use docta_worldgen::split::Wording;
    use docta_worldgen::templates::link as write;
    use rand::rngs::ChaCha8Rng;
    use rand::{Rng, SeedableRng};
    use std::collections::BTreeSet;

    let mut picks = ChaCha8Rng::seed_from_u64(7);
    let seen: BTreeSet<String> = (0..200)
        .map(|_| write(Pred::LivesIn, "Orlan Teste", Wording::Seen, &mut picks).template)
        .collect();
    assert_eq!(seen.len(), 6);

    let (mut a, mut b) = (ChaCha8Rng::seed_from_u64(7), ChaCha8Rng::seed_from_u64(7));
    write(Pred::LivesIn, "Orlan Teste", Wording::OodHeld, &mut a);
    write(Pred::LivesIn, "Orlan Teste", Wording::ValHeld, &mut a);
    assert_eq!(
        a.next_u64(),
        b.next_u64(),
        "a held-out link must not move the stream"
    );
}
