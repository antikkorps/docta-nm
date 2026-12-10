# Design: no sentence structure owned by one predicate

Status: decided 2026-12-03; step 2 as built is in "Decided: shared frames"
below, which replaces the per-structure twins of "The rule".

## Why (measured 2026-12-03 on ref-a-106, scripts in the session notes)

- Seed 1 recites on val comparisons (founding 0.45 AUC, population 0.34)
  while it reads them on test (0.98, 0.97). Walking the question between the
  seen and the val wording changes nothing for founding (0.45-0.48 on val
  worlds, 0.98 on test worlds): the block follows val's **excerpts**.
- Val writes each predicate with one held-out clause. Swapping only its
  words for a seen clause of the same predicate, names, numbers and frames
  kept, gives seed 1 back: founding 0.454 -> 0.984, population 0.337 ->
  0.933, birth 0.685 -> 0.949. Seed 2 reads them as written (0.98-1.00).
- The three clauses that fail copy a structure that, in train, only one
  other predicate writes:

  | Val clause | Copies | Owned in train by |
  |---|---|---|
  | `{s} has {o} inhabitants.` | `{s} has {o} members.` | members |
  | `The birth of {s} dates back to {o}.` | `The founding of {s} dates back to {o}.` | founding |
  | `{s} has a founding year of {o}.` | `{s} has a population of {o}.` (no unit) | population |

  Clauses whose structure several predicates share (`The X of {s} is {o}.`,
  six predicates) transfer: there the carrier word must be read.
- On test worlds, turning `has a population of N` into `has a founding year
  of N` in "enough" population comparisons: seed 2 drops to P(enough) 0.22,
  seed 1 stays at 0.83. Seed 1 reads the structure in comparisons (on
  one-hop questions it reads the word, both drop to about 0.47).
- Nothing in train makes the word worth reading: among "not enough"
  comparisons, an excerpt states another predicate of an asked entity in the
  structure the asked predicate uses in 0.7% (one-hop 0.4%), for the one
  structure two city predicates share. Yet an excerpt states another
  predicate of the entity that lacks the asked fact in 89.5% (another number
  in 81.3%): the sentences are there, written in structures of their own.

So the generator, not the core, made "this structure means this predicate"
a valid rule. Seed 2 shows the data are enough to learn otherwise; the rule
below makes the shortcut cost something.

## The rule

**In train, every sentence structure a predicate uses is also used by
another predicate of the same entity kind.** A twin only removes the
shortcut if both can be said of the same entity: a city never has members,
so "structure + kind" would still name the predicate.

- Kinds and their predicates: city (founding, population, elevation, seat
  of a guild by link), person (birth, height, home, guild), guild (founding,
  members, seat).
- **Structure key**: written by hand beside each clause in `clauses.rs`
  (e.g. `the-X-of-s-is-o`, `s-has-a-X-of-o`, `s-has-o-X`), units part of the
  key (`s-has-a-X-of-o-metres` differs). Hand-written, because a structure
  is what a reader could key on, which no regex states reliably.
- **Test** (`worldgen/tests/structures.rs`): among seen clauses, each key
  covers at least two predicates of one kind. Listed exemptions only (see
  "Sealed sets").
- Twins are **new seen clauses**, never a val or ood clause, nor one a
  sealed test already names (`tests/ood.rs`, `val_held.rs` extend to keys).

## Sealed sets

Applied to the letter, the rule collides with ood. Two predicates carry a
year (founding, birth), and they are not of one kind. `{o} is the year {s}
was founded.` is founding-only; its only twin is a birth sentence of that
structure, and that is ood's birth clause.

- **Decided (a):** an explicit, tested exemption list: structures left to
  one predicate on purpose because a sealed set judges exactly that case.
  ood then measures whether the habit of reading the carrier word reaches a
  structure nothing protects. Short and counted: each exemption is a
  shortcut left in train. Guilds, with two numeric predicates, take one or
  two declared exemptions rather than awkward twins.
- (b), set aside: a twin very close to ood's clause; ood would judge less.

### Val's clauses, classified before any reference

Val writes each numeric predicate with one held-out clause
(`phrasings.rs`: `p(seen, held_out, val_held)`). Whether the rule can cover
its structure decides how a val score reads:

| Predicate | Val clause | Structure owned in train by | Covered? |
|---|---|---|---|
| founding | `{s} has a founding year of {o}.` | population (city, no unit) | **yes**, with a unitless city twin of another predicate (elevation) |
| elevation | `{s} stands {o} metres above sea level.` | elevation itself | nothing to cover (seed 1 transfers, 0.97) |
| population | `{s} has {o} inhabitants.` | members (guild) | no: a city twin would be val's clause |
| birth | `The birth of {s} dates back to {o}.` | founding (city, guild) | no: the only person year is birth itself |
| members | `At the last census, {s} had {o} members.` | population (city) | no: a guild twin would be val's clause |
| height | `At {o} centimetres stands {s}.` | elevation (city, other unit) | no: same |

Read with seed 1's AUC by epoch, three of these explain its erosion: as the
owner of a structure takes off on test (epochs 4-6), the val family that
borrows it falls: height (0.91 -> 0.77) as elevation rises (0.79 -> 0.95),
members (0.96 -> 0.84) as population rises (0.79 -> 0.94), population
inverts (0.47 -> 0.34) as members rise (0.86 -> 0.99); birth fits less well
(founding was already high at epoch 4). One seed: a correlation, not a
proof. Once a predicate is learnt by its structure, the structure is
reserved to it.

Four of six copy a structure **of another kind**: the same-kind rule
cannot reach them without writing val's own clause into train, so they stay
as de facto exemptions. Predictions to write before the reference:
founding repaired on val (covered); population, birth, members and height
say whether reading the carrier word, learnt where the rule protects it,
transfers to structures it does not.

### Ood's clauses, classified the same way (no ood score read)

| Predicate | Ood clause | Structure owned in train by | Reads as |
|---|---|---|---|
| founding | `In {o}, {s} was founded.` | birth (`In {o}, {s} was born.`, person) | transfer test (another kind) |
| birth | `{o} is the year {s} was born.` | founding (city, guild) | transfer test, the declared exemption |
| population | `The population of {s} is {o}.` | shared (`The X of {s} is {o}.`, six predicates) | already shared: read the word |
| elevation | `The elevation of {s} is {o} metres.` | elevation itself (`The altitude of {s} is {o} metres.`) | own structure |
| members | `{o} members belong to {s}.` | members itself (`{o} fellows fill the ranks of {s}.`), population (`{o} inhabitants live in {s}.`) | own structure, shared with another kind |
| height | `{s} stands at {o} centimetres.` | height itself (`{s} stands {o} cm tall.`) | own structure |

Predictions for the single ood reading follow from it: population,
elevation, members and height should hold for a core that reads the word;
founding and birth say whether the habit transfers to a structure only
another kind owns. Link clauses (home, guild, seat) are classified with the
keys in step 2.

## Decided: shared frames (step 2)

The inventory showed that almost every seen structure belongs to one
predicate (cities: 2 to 4 of 29 clauses shared; guilds 2 of 29): twins for
all would be about 70 awkward sentences, and would still not reach the four
val clauses that copy another kind. Decided instead (maintainer,
2026-12-03): a few **generic frames whose carrier noun is a slot**, drawn
for a quarter of seen sentences (`--frame-weight`, tuned once on the
trial). The unit is a carrier word, not part of a structure.

| Frame | Predicates |
|---|---|
| `For {s}, the N is {o}.` | all |
| `{s} is listed with a/an N of {o}.` | population, elevation, birth, height (not founding: near val's clause; not guilds: members alone there) |
| `Records put the N of {s} at {o}.` | the six numeric |
| `As far as {s} goes, the N is {o}.` | all |
| `{o} is on record as the N of {s}.` | cities and guilds (not people: near ood's birth clause, and height alone left) |

Nouns: founding year; population, headcount; elevation, altitude (metres);
membership; birth year; height (centimetres); home; guild; seat (two where
train already writes a synonym, so the noun is not one keyword to spot).
`The N of {s} is {o}.` and `{o} is the N of {s}.` are val's or ood's own
structures, left out; the first already serves seven predicates in train,
so ood's population, seat, home and elevation clauses are no closer than
before. Guards (`tests/shared_frames.rs`): a frame serves no predicate of a
kind or at least two; no (frame, predicate) has a val or ood clause's key;
about a quarter of seen sentences take one; val and ood never do; frames
take a pronoun only where the pronoun grammar finds one natural (the second, third and last frames above:
"It is listed with...", "Records put its population at...", "{o} is on
record as its seat."; never "For it, ..." or "As far as it goes, ...").
**The pronoun decides, the frame gives way** (maintainer, 2026-12-03): the
pronoun is drawn as without frames; a frame it cannot say is drawn again
among those it can, else the sentence keeps its own clause. Side effect:
sentences said by pronoun use the frames that take one a little more, and
home and guild, whose frames take none, keep their own clause there, so a
framed home or guild sentence is a little rarer right after one about the
same subject (absorbed by the framed-presence guard, 0.05). No
sentence said by pronoun without frames loses its pronoun (tested, mentions
off). Drawn on their own stream (3): at `--mention-rate 0`, val and ood are
byte for byte `data/`, train and test differ only in source text.

## What a structure reader sees must not become a cue (decided)

Guard, in `tests/quality.rs` beside the citation guard: the share of
questions whose asked entity has a **sentence in a shared frame** is equal
between answerable and unanswerable questions, shape by shape (3,000
worlds, bound 0.05, about four spreads). A **lookalike** (another
predicate's sentence in a frame the asked one takes) is commoner around
unanswerable questions by construction, since each entity withholds one
fact; telling it apart takes reading its noun, which is the point. It is a
trial measure, presented as the intended effect, not a guard:

| Shape | Framed sentence on the asked entity (unanswerable / answerable) | Lookalike (unanswerable / answerable) |
|---|---|---|
| chain | 0.754-0.759 / 0.759-0.774 | 0.68-0.70 / 0.57 |
| compare | 0.748-0.766 / 0.764-0.782 | 0.69-0.70 / 0.59-0.60 |
| retrieve | 0.510-0.570 / 0.510-0.538 | 0.48-0.54 / 0.33-0.35 |

Lookalikes come from the worlds' sources, through the search, like
mentions: **no excerpt is ever written into an example** (the core learns
on what the loop shows it). When mentions return (step 5), measure whether
the core reads a framed sentence as a mention, and consider keeping mentions
out of `As far as {s} goes`, heavy with an aside after the name.

## Measure: a structure-only classifier

What the rule removes is measured, not set by eye. A diagnostic classifier
reads each excerpt sentence as its structure key and its names, without the
carrier words, and predicts Evaluate's label; run on today's examples
(expected near-perfect on comparisons: the starting point), then on the
trial generation, where its drop is what the rule took away. The keys are
ground truth: used for diagnosis only, never as a core's input. Indicative
target: it errs on at least a quarter of "not enough" comparisons (the
ceiling is the 81% above). Run at several frame weights on the trial, to
tell whether a quarter is too much; the weight is then set once.

## Mentions off, and their own random stream

The structures are measured alone, then the mentions (#109, merged, data
not regenerated), each with its regeneration and reference (about 21 h of
compute each); mixed, neither effect could be told.

- `--mention-rate` (default 1/3; 0 turns them off).
- Today a zero rate would still reshuffle every world: rand 0.9's
  `random_bool(0.0)` draws a `u64` anyway, the mention's entity and wording
  are drawn from the world stream, and the pronoun guard (no pronoun after a
  mention it could stand for) conditions the `BY_PRONOUN` draw on a mention.
  So mentions move to **their own `ChaCha8Rng`**, seeded from the world seed
  XOR a constant, as comparison wordings did in #105.
- **Test:** at rate 0, the world stream is the one the generator drew before
  #109: checked once against `data/` (generated 2026-12-02 before #109),
  ignoring the schema field and `"mention": null`; kept as a test that the
  rate changes no draw outside the mention stream.

## Checks after regeneration, before any training

- The per-family no-reading regression (counts + question shape), as after
  #106, with two more cues: whether a framed sentence is on the asked
  entity, and how many. If it rises, the frames opened a cue nobody looked
  for.
- The lookalike share, by shape and label (the intended effect).
- The pronoun share, train against val and ood: frames now add pronouns in
  train and test (0.176 against 0.169 on 1,000 worlds), while val and ood
  keep the old rate. A drop on val could come from a pronoun gap, not from
  the frames: the reference is also read
  per family split by whether the carrier sentence uses a pronoun, and a
  lower frame weight, if the structure-only classifier already falls there,
  narrows the gap too.
- The no-reading floors and search recall, old data against new.

## Steps (one PR each)

Steps 1-3 run now: no training, and they serve whatever is decided. Step 4
waits for three readings: the regularisation arm; the three seeds of the
current reference (does seed 1's profile repeat?); the structure-only
classifier on the trial (if it does not drop clearly, the regeneration is
not worth 21 h).


1. Mentions on their own stream, `--mention-rate`; at 0, worlds equal to
   `data/` (TDD).
2. Shared frames, their guards, the framed-presence guard (as decided above).
3. Trial generation (mentions off): structure-only classifier at several
   weights, lookalike share, no-reading regression with the framed cues,
   floors. Frame weight set once.
4. Regeneration (mentions off), reference: seed 1 first, read as soon as it
   ends with the carrier-word probe and the four-cell table (test/val worlds
   x seen/val question, excerpt rewrite as fifth column); if it reads the
   word in comparisons, the answer is there in about 7 h. Seeds 2 and 3
   then measure the spread.
5. Mentions on, regeneration, reference.

## Read with every arm

The carrier-word probe joins the standard table of each arm, beside the four
cells. Step 4 starts with seed 1 alone, predictions written before; its
criterion is that all three seeds read, not the median.
