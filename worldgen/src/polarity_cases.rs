//! The cases a negated fact makes of a one-hop question, and the links of
//! a world that can still make each (docs/design-negation.md).
//!
//! A link and its negated fact are a pair: "Orlan lives in Varnelle",
//! "Orlan does not live in Brask". A question asks one of the two, and the
//! sources state one, both or neither. Left to chance the cases come in
//! the world's proportions, a few of them almost never; crate::negated_questions
//! draws the case first, then a pair here that makes it.

use crate::corpus::Source;
use crate::model::{Fact, World};
use std::collections::BTreeSet;

/// A link and the negated fact of the same subject and relation.
#[derive(Clone, Copy)]
pub(crate) struct Pair<'a> {
    pub plain: &'a Fact,
    pub denial: &'a Fact,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Case {
    /// The denial asked, it alone stated.
    Alone,
    /// The denial asked, both stated.
    Beside,
    /// The link asked, both stated.
    PlainBeside,
    /// The denial asked, only the link stated.
    PlainOnly,
    /// The denial asked, neither stated.
    Neither,
    /// The link asked, only its denial stated.
    PlainDenialOnly,
}

impl Case {
    /// The odds of a case among those of its kind a world can make. One
    /// that needs the link unstated is open in few worlds (an entity
    /// leaves one fact out): drawn evenly it would be met half as often.
    pub(crate) fn odds(self) -> u32 {
        match self {
            Case::Alone | Case::Neither => 8,
            Case::Beside => 3,
            Case::PlainOnly => 2,
            Case::PlainBeside | Case::PlainDenialOnly => 1,
        }
    }

    fn asks_denial(self) -> bool {
        !matches!(self, Case::PlainBeside | Case::PlainDenialOnly)
    }

    /// Whether a pair whose link and denial are stated so makes this case.
    fn fits(self, plain: bool, denial: bool) -> bool {
        (plain, denial)
            == match self {
                Case::Alone | Case::PlainDenialOnly => (false, true),
                Case::Beside | Case::PlainBeside => (true, true),
                Case::PlainOnly => (true, false),
                Case::Neither => (false, false),
            }
    }
}

pub(crate) fn stated(sources: &[Source], fact: &Fact) -> bool {
    sources.iter().any(|s| s.facts.contains(&fact.id))
}

/// Whether the subject's one other negated fact is stated the other way.
/// A question on a denial is asked only of such a subject: with or without
/// an answer, the sources deny one thing of it, so a subject nothing is
/// denied of never says "no answer" by itself. That is a person; a guild
/// has one link.
fn paired(world: &World, sources: &[Source], d: &Fact) -> bool {
    let other = |f: &&Fact| f.negated && f.subj == d.subj && f.id != d.id;
    let others: Vec<&Fact> = world.facts.iter().filter(other).collect();
    others.len() == 1 && stated(sources, others[0]) != stated(sources, d)
}

/// The pairs of `world` that make `case`, none of whose two facts is in
/// `used` (what the world's other questions already rest on). A link a
/// source lies about is a trap's question's, so it is used and no case is
/// made of it (worldgen/tests/polarity_cases.rs guards it).
fn candidates<'a>(
    world: &'a World,
    sources: &[Source],
    case: Case,
    used: &BTreeSet<&str>,
) -> Vec<Pair<'a>> {
    let link = |d: &Fact| {
        let same = |f: &&Fact| !f.negated && f.subj == d.subj && f.pred == d.pred;
        world.facts.iter().find(same)
    };
    let denials = world.facts.iter().filter(|f| f.negated);
    let pairs = denials.filter_map(|denial| link(denial).map(|plain| Pair { plain, denial }));
    let free = |p: &Pair| !used.contains(&*p.plain.id) && !used.contains(&*p.denial.id);
    let makes = |p: &Pair| {
        case.fits(stated(sources, p.plain), stated(sources, p.denial))
            && (!case.asks_denial() || paired(world, sources, p.denial))
    };
    pairs.filter(|p| free(p) && makes(p)).collect()
}

/// What a turned question asks: a denial, or a link beside its denial, a
/// person's or a guild's. The kind is drawn before the case, and only among
/// the kinds the world can make both with and without an answer, so that
/// neither "not" nor whose link is asked says anything of having one. Left
/// to the pairs a world holds, a guild (one fact left out of three) had its
/// link asked without an answer more often than a person (one of four).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Denial,
    PersonLink,
    GuildLink,
}

impl Kind {
    const ALL: [Kind; 3] = [Kind::Denial, Kind::PersonLink, Kind::GuildLink];

    /// A link is asked a little more often than a denial: its case
    /// without an answer is the scarcest of the six. Of the links, a
    /// person has two and a guild one.
    pub(crate) fn odds(self) -> u32 {
        match self {
            Kind::Denial => 3,
            Kind::PersonLink => 3,
            Kind::GuildLink => 1,
        }
    }

    pub(crate) fn asks_denial(self) -> bool {
        self == Kind::Denial
    }

    /// The cases of this kind a question with an answer can be turned
    /// into, or one without.
    pub(crate) fn cases(self, answerable: bool) -> &'static [Case] {
        match (self.asks_denial(), answerable) {
            (true, true) => &[Case::Alone, Case::Beside],
            (true, false) => &[Case::Neither, Case::PlainOnly],
            (false, true) => &[Case::PlainBeside],
            (false, false) => &[Case::PlainDenialOnly],
        }
    }

    /// Whether a pair of this subject is of this kind. A denial is asked
    /// of whoever is denied twice (see `paired`), which is a person.
    fn holds(self, world: &World, pair: &Pair) -> bool {
        let subject = world.entity(&pair.plain.subj).map(|e| e.kind);
        match self {
            Kind::Denial => true,
            Kind::PersonLink => subject == Some(crate::model::Kind::Person),
            Kind::GuildLink => subject == Some(crate::model::Kind::Guild),
        }
    }
}

/// The pairs of `world` that make `case` in `kind`.
pub(crate) fn pairs<'a>(
    world: &'a World,
    sources: &[Source],
    (kind, case): (Kind, Case),
    used: &BTreeSet<&str>,
) -> Vec<Pair<'a>> {
    let all = candidates(world, sources, case, used).into_iter();
    all.filter(|p| kind.holds(world, p)).collect()
}

/// The kinds `world` can still make both with and without an answer.
pub(crate) fn open(world: &World, sources: &[Source], used: &BTreeSet<&str>) -> Vec<Kind> {
    let makes = |kind: Kind, answerable| {
        let mut cases = kind.cases(answerable).iter();
        cases.any(|c| !pairs(world, sources, (kind, *c), used).is_empty())
    };
    let both = |kind: &Kind| makes(*kind, true) && makes(*kind, false);
    Kind::ALL.into_iter().filter(both).collect()
}
