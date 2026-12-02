# Design: hard cases in the worlds (mentions)

Status: proposed, 2026-12-02, amended after review the same day. Plan only:
no code before the maintainer has read it. Decisions marked **(open)** are his.

## Why

Measured on 2026-12-02 (scripts in the session notes; numbers on the data
regenerated after #105 and #106, unless said):

- A logistic regression on 9 counts (words shared with the question, names
  found, numbers, years, excerpts...) guesses Evaluate's label without
  reading at AUC 0.60–0.78 in 16 of 20 question families, on val, test and
  ood alike, and identically before #106. The global 0.544 hid it, since the
  cue points a different way in each family.
- The core reads comparisons (92–97 balanced where the count cue is wrong)
  and most one-hop questions (80–88), but not the city or guild a person
  belongs to (60–65), and not chains judged whole (50–59).
- Split by the orchestrator (`CoreChainModel`), chains reach 79.0 where the
  cue is wrong. The second hop is read (85.6). The first hop is not: the core
  accepts every candidate bridge (AUC 0.558).
- But a rule with no model does better on that first hop (85.2): no wrong
  candidate is ever of the bridge's kind. And "the asked name is in the
  window" separates a sentence about the asked entity from one about another
  at 97.2%. Only 4% of chains have two candidates carrying the asked fact.

In short, in these worlds "the right kind of sentence is present near the
right name" is almost always enough. No score can then tell reading from
spotting, and the core has no reason to learn to tie a value to its entity.

## What the generator does today (read in `worldgen/src`)

- `world.rs`: a person has exactly one `lives_in` city and one `member_of`
  guild; a guild has one `based_in` city. No other link exists.
- `sources.rs`, `grammar.rs`: each sentence states one fact about one named
  subject (or its pronoun). A second name appears in a sentence only as the
  object of a link ("X lives in C").
- So a sentence near the asked name is about it, and a name revealed next to
  a person is always its city or its guild, never a decoy of the same kind.

## Proposal: mentions (decided direction, details open)

A clause may **name a second entity of the world that it states nothing
about**, in wordings that speak of the text, not of the world (see "No
unrecorded relations" below):

- "Varnelle, not to be confused with Brask, was founded in 1432."
- "Orlan Teste lives in Varnelle, a name often written next to Brask."
- "Named with Brask in the old lists, Varnelle was founded in 1432."

**The mention's position is drawn, in equal parts:** before the subject (as
a frame; `frames.rs` already wraps clauses with a prefix, "In the archives,
{c}."), after the subject (as an aside), or after the object. Otherwise "the
asked name is the first name" and "the bridge is the first name after the
link word" would solve every hard case by position alone.

This one mechanism makes the three hard cases:

| Hard case | Example | What it breaks |
|---|---|---|
| A sentence cites the asked entity but states the predicate on another | asked Brask's founding year; "Varnelle, not to be confused with Brask, was founded in 1432." | "name in window" (97.2%) |
| Two candidate bridges of the same kind, both carrying the asked fact | "X lives in Varnelle, a name often written next to Brask." Both cities have a founding year | the second hop picking the bridge alone (4% today) |
| A person next to two entities of the bridge's kind | the same sentence: "lives in" ties one, the mention names the other | "a link word is present" (85.2%) |

A mention carries no fact, so `facts`, `answer` and `required_*` do not
change. Considered and kept aside: a new link predicate (`works_in` a second
city). It makes case 3 stronger, but costs a predicate, its questions and its
ood wordings; to revisit only if mentions are not enough.

## No unrecorded relations **(open)**

Facts live in sources and in ground truth. "A rival of Brask" or "a friend
of Mira Sol" would assert relations that exist nowhere in `facts`, and could
later trouble Confront if two sources disagree on them. Two ways out:

- **Proposed:** wordings about the text, which assert nothing about the
  world ("not to be confused with", "named with ... in the old lists", "a
  name often written next to").
- Or record such relations as facts that no question ever asks. That adds
  facts per entity and touches the "one withheld fact per entity" guarantee,
  so it costs more.

## Guards: not creating a new shortcut (the #106 lesson)

- **Independent of the label.** Whether a sentence gets a mention is drawn per
  sentence at a fixed rate, before and regardless of withholding and
  questions. The mentioned entity is drawn among the world's entities of the
  chosen kind, withheld facts included. So mentions are as common in "enough"
  and "not enough" examples, in every shape.
- **Wordings split like the rest.** Mention frames come in seen, val-held and
  ood-held sets, like asides and frames; `tests/ood.rs` and `val_held.rs`
  extend to them.
- **Pronouns.** A pronoun never follows a sentence holding a mention, so a
  pronoun's antecedent stays unambiguous and ground truth stays right.
  (Ambiguous pronouns are a real-text case for later, not this change.)
- **Quality test** (`tests/quality.rs`): mention rate equal, within a bound,
  between answerable and unanswerable questions and across families.

## Keep easy examples

If every sentence held a mention, worlds would stop looking like text and the
core could learn "everything is a trap". Proposed rate: about one sentence in
three **(open)**. Every score is then also read on two subsets: examples whose
excerpts hold a mention that matters to the question (hard) and the rest
(easy).

## Stop criterion (written before code)

A rough count from `world.rs` (3–5 cities, 2–3 guilds, 4–8 persons, uniform
draws) says about one question in three would get a mention that matters at
one sentence in three: the count cue would stay right in about two thirds of
cases, so 0.60 is unlikely. Hence, measured on the regenerated data before
any training:

1. **Firm condition:** enough hard cases to score the "cue wrong" half: at
   least **(open: 300 proposed)** examples per family and per label in test
   where the count cue is wrong. Checked first on a **trial generation of a
   few hundred worlds**, before the full regeneration; the mention rate is
   tuned there.
2. **Target, not a gate:** no family above 0.60 in the per-family no-reading
   regression (fit on train, read on val, test, ood). No further generator
   change if it is missed after **(open: one proposed)** iteration; the
   regression stays a permanent check after every `just gen`.
3. **No-reading floors, reported beside every score:** "the asked name is in
   the window" (97.2% today), "the asked name is the first name of the
   sentence", "the bridge is the first name after the link word", the first
   hop's link-word rule (85.2%), the share of chains with two candidates
   carrying the asked fact (4%), and the Read position guess (+0.4 pts).

## Effects on search, measured before and after

A name will appear in more sources while search returns 5 per query, so
sources that only mention a name may push out the one stating the fact.
Reported at step 3, old data against new: the share of questions whose
needed sources are in the first 5, the share of examples already enough
after the first round, and the fake models' scores (`just baseline`). Without
them a drop in the third A reference could not be attributed.

## What it costs in the rules

- **Schema v3.** A phrasing's template gains a mention slot (`{m}`) and each
  phrasing lists its `mentions` (ground truth, never a model input). Readers
  accept the current version only, so the loader, `rule_evaluate`'s template
  patterns, `templates_seen.json` and the scratch diagnostics move to v3.
- **`tests/quality.rs`:** the new mention-rate test. The "no shortcut to
  abstention" guarantees are unchanged (mentions add no fact).
- **ood sealing:** ood-held mention frames, guarded in `tests/ood.rs`.
- **Data:** one regeneration, then a third A reference (two seeds, about
  7 h). Delex data do not change.

## Steps (one PR each)

1. Worldgen: mentions, their wording sets and guards (TDD), schema v3.
2. Readers and rules on v3 (loader, `rule_evaluate`, templates).
3. Trial generation (a few hundred worlds): hard-case counts, floors, mention
   rate. Then regenerate; stop criterion, floors and search effects reported
   before training.
4. New A reference, two seeds; read it split by cue and by hard/easy subset;
   rerun the chain split (`CoreChainModel`) and its first-hop score.

Then, in order: the first hop trained as a full arm (its floor will have
dropped), splitting never-seen chain wordings (`decompose.py` splits 0% of
val and ood chains today), the bridge flag last.

## Known cue left out of scope

Founding years of cities (800–1499), of guilds (1500–1799) and birth years
(1820–1999) are drawn from disjoint ranges (`world.rs`), so a year tells the
kind of what it dates. Not changed here; watched in the no-reading
regression.

## Open decisions

- The mention rate (one sentence in three to start, tuned on the trial
  generation).
- Which kinds a mention may name (same kind as the subject, and the bridge's
  kind in link sentences, proposed).
- How many generator iterations before keeping the data as they are (one
  proposed).
- The minimum of hard cases per family and label in test (300 proposed).
- Wordings about the text, or relations recorded as facts never asked
  (wordings proposed).
