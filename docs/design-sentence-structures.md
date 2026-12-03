# Design: no sentence structure owned by one predicate

Status: proposed, 2026-12-03, amended after review the same day. Open points
at the end are the maintainer's.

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

## Lookalikes must not become a cue

If a lookalike (another predicate in the asked predicate's structure, on an
asked entity) showed up only in "not enough" examples, "lookalike present =>
not enough" would replace one shortcut by another. Guard, in
`tests/quality.rs` beside the citation guard: the share of asked entities
carrying a lookalike is equal, within a bound, between answerable and
unanswerable questions, shape by shape. Lookalikes come from the worlds'
sources, through the search, like mentions: **no excerpt is ever written
into an example** (the core learns on what the loop shows it).

## Measure: a structure-only classifier

What the rule removes is measured, not set by eye. A diagnostic classifier
reads each excerpt sentence as its structure key and its names, without the
carrier words, and predicts Evaluate's label; run on today's examples
(expected near-perfect on comparisons: the starting point), then on the
trial generation, where its drop is what the rule took away. The keys are
ground truth: used for diagnosis only, never as a core's input. Indicative
target: it errs on at least a quarter of "not enough" comparisons (the
ceiling is the 81% above); the twins' draw weight is tuned once on the
trial.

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
  #106: if it rises, the twins opened a cue nobody looked for.
- The lookalike share against the target, by shape and label.
- The no-reading floors and search recall, old data against new.

## Steps (one PR each)

Steps 1-3 run now: no training, and they serve whatever is decided. Step 4
waits for three readings: the regularisation arm; the three seeds of the
current reference (does seed 1's profile repeat?); the structure-only
classifier on the trial (if it does not drop clearly, the regeneration is
not worth 21 h).


1. Mentions on their own stream, `--mention-rate`; at 0, worlds equal to
   `data/` (TDD).
2. Structure keys, the structures test with its exemptions, twins, the
   lookalike balance guard.
3. Trial generation (mentions off): lookalike share, no-reading regression,
   floors. Twin weight tuned once.
4. Regeneration (mentions off), reference: seed 1 first, read as soon as it
   ends with the carrier-word probe and the four-cell table (test/val worlds
   x seen/val question, excerpt rewrite as fifth column); if it reads the
   word in comparisons, the answer is there in about 7 h. Seeds 2 and 3
   then measure the spread.
5. Mentions on, regeneration, reference.

## Open points (maintainer)

1. The exemption list as it comes out of step 2, guilds included.
2. Whether the limited reach on val (one of the three failing families
   covered; the other two read as transfer tests) justifies steps 3-5 now,
   or after the regularisation arm reads.
