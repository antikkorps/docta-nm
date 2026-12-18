# question-wordings: three more ways to ask each predicate

Written 2026-12-18 20:52, before the generator is changed and before any
training. Follows `experiments/date-roles`: the population loss of seed 2
was read as the swing of questions whose wording train never saw, and
Franck's rule is that a known weakness is treated before a tour.

## What is treated

Each predicate is asked in three wordings in train, val asks it in a fourth.
In the training reports of the date-roles arm (five seeds, epochs 1, 2, 3)
the val wording of population goes 92, 94, 83 on seed 2 and stays at 98 or
more elsewhere; the val wording of the guild moves between 9 and 100 from
one epoch to the next on four seeds of five. The reference swings as much.

## The arm

A generator option, `--question-weight`: the share of train's and test's
one-hop and two-hop questions asked in one of three added wordings of their
predicate, drawn on a stream of its own. 0 asks none and moves no byte. val
and ood never take it; no added wording is a val or an ood one. The added
wordings bring question words train did not have ("When", "Where") and
cross frames between predicates ("How many ... does {s} have?" for
population, "How high does {s} ..." for elevation and height). The guild
still gets no "What is the ... of {s}?": val's own stays unseen.

Data: the loop of record's recipe plus `--question-weight 0.5` (each of
the six wordings of a predicate asked about as often). Read only, with date
roles (code of branch `date-roles-ood` plus this step), seeds 2 and 3:
the two seeds that lost, one on population, one on the guild. The measure
is the training report's line per val wording; no loop is needed for it.

## Predictions

- W1. "How many inhabitants does {s} have?" at 95 or more at each of the
  three epochs, on both seeds.
- W2. "What is the guild of {s}?" at 80 or more at each of the three
  epochs, on both seeds (lowest now: 28 on seed 2, 9 on seed 3).
- W3. Nothing lost: at epoch 3, every other val wording within 3 points of
  the date-roles arm on the same seed, and the val exact answer not more
  than 1 point under it (83.2 on seed 2, 75.7 on seed 3).

W1 and W3 held: the option goes into the recipe and the tour is proposed
with it. W2 missed: the guild's swing stays a named weakness and is brought
to Franck before any tour, with the next arm (the guild asked with "What"
in train under another noun). W3 missed: the option does not go in.

Limits said before the run: two seeds, chosen because they lost; a wording
of val one noun away from a train one ("residents" for "inhabitants") is
easier than before, so W1 held shows the treatment works on this wording,
not that any unseen wording holds; ood stays the judge of that, read once
in the tour.

## After the independent review, before the data (2026-12-18 21:21)

The arm was stopped before its data were built and four wordings changed:
one sat a preposition away from ood's guild question, three read badly.
What the review found and the arm keeps, said before the run:

- "What guild does {s} belong to?" gives train a "What" that asks a guild.
  Val's "What is the guild of {s}?" stays unseen as a sentence, but W2 is
  easier than with the "What is the ... of" crossing alone.
- Franck's decision the same evening: "When" is answered by the whole date
  where the source gives one. That is a step of its own (the answer becomes
  several words), so the two "When" wordings left the step before the data
  were built, replaced by two that ask the year in so many words. No added
  wording asks "When"; the arm section above still names it, wrongly.
- Before any tour with the option, two things outside the arm's data are
  to be fixed: the rule models tell a name from a number by "which" or
  "who" in the question (wrong for "Where", "In what city", "Which year"),
  and the added wordings are exported in the list the real-text and
  delexicalised question builders draw from.

## What the night does with the reading (Franck, 2026-12-18 23:06)

Decided with Franck before the first seed ends, so nothing waits for him:

- W1, W2 and W3 held: the option goes into the recipe and the full tour is
  launched in the night (five seeds, date roles, the added wordings).
- W1 and W3 held, W2 missed: no tour with a known weakness. A second short
  arm is written and launched: train also asks the guild with "What is the
  ... of {s}?" under another noun, seeds 2 and 3. The tour follows its
  reading.
- W3 missed, or W1 missed: nothing long is launched; the seeds are read in
  full and the reading waits for Franck.

The arm's data, as built: worlds generated at 826d09c; val and ood worlds
and Read's val identical to the tour's reference (`cmp`); the worlds
regenerated with the later fixes of the rules and names (8bbe344) are
identical to the arm's, byte for byte.

## Reading (2026-12-19 00:51)

Both seeds ended (three epochs each, about 56 minutes a seed). Share of val
questions answered exactly, in percent, epochs 1, 2, 3.

| | seed 2, date roles | seed 2, added wordings | seed 3, date roles | seed 3, added wordings |
|---|---|---|---|---|
| "How many inhabitants does {s} have?" | 92.3, 94.1, 83.5 | 100.0, 99.6, 100.0 | 99.6, 100.0, 100.0 | 98.7, 99.8, 100.0 |
| "What is the guild of {s}?" | 28.0, 90.8, 100.0 | 98.3, 99.3, 97.6 | 20.8, 9.2, 69.3 | 99.3, 95.4, 99.6 |
| val exact answer | 74.9, 77.7, 83.2 | 71.3, 76.7, 72.9 | 70.3, 64.4, 75.7 | 86.2, 86.0, 85.9 |

- **W1 held.** Lowest value 98.7, threshold 95.
- **W2 held.** Lowest value 95.4, threshold 80.
- **W3 missed on seed 2, held on seed 3.** Seed 2 ends 10.3 points under
  the date-roles arm (threshold: 1 point). Seed 3 ends 10.2 points over it,
  and none of its wordings ends more than 1.2 points under.

By Franck's rule, W3 missed: no tour is launched, and nothing else long.
The data of the tour are being built in the night (no training); the
build stops by itself at the sums check and the data wait.

### Where seed 2 loses

Epoch 3, added wordings against date roles, wordings that move by more
than 3 points:

| val wording | date roles | added wordings |
|---|---|---|
| "…, who was born earlier?" | 99.4 | 36.7 |
| "…, which was founded earlier?" | 99.0 | 39.6 |
| "…, which has more members?" | 99.6 | 50.0 |
| "…, which has the larger population?" | 83.8 | 50.4 |
| "…, which lies higher?" | 66.0 | 78.3 |
| "What city is the seat of {s}?" | 88.2 | 95.6 |
| "How many inhabitants does {s} have?" | 83.5 | 100.0 |
| inhabitants of the city that holds the seat of {s} | 40.5 | 66.4 |
| inhabitants of the city that is home to {s} | 60.2 | 80.1 |
| founding year of the city that holds the seat of {s} | 36.7 | 30.7 |
| founding year of the city that is home to {s} | 62.1 | 58.9 |

The loss is in the comparisons: four of the six val comparison wordings
fall to the level of a coin, or under it for the two that compare years.
The arm adds no comparison wording; it changes only how a single predicate
is asked. Outside the comparisons, five wordings gain 7 to 26 points and
two chain wordings lose 3.2 and 5.9.

### The comparisons swung before this arm

The same six val wordings in the date-roles arm, five seeds, epoch 3
(lowest of the three epochs in brackets):

| seed | at the level of a coin at some epoch |
|---|---|
| 1 | none (lowest 82.5) |
| 2 | larger population 83.8 (52.7), lies higher 66.0 (22.8), more members 99.6 (58.9) |
| 3 | born earlier 50.4, more members 53.0, founded earlier 49.7; taller 99.9 (48.4) |
| 4 | taller 67.0 (47.2) |
| 5 | born earlier 80.4 (28.6), founded earlier 69.9 |

On seed 3 the added wordings arm has all six at 83.7 or more at epoch 3,
where the date-roles arm had three at 50. So the comparison wordings fall
on one seed and rise on the other under the same option: with two seeds
the arm cannot say that the option moves them. What it does say:

- the weakness the arm treated (a single predicate asked in a held
  wording) is closed on both seeds, at every epoch;
- the held comparison wordings are a second weakness of the same kind,
  seen on four seeds of five before the arm, and now the largest swing on
  val. It is untreated.

Not decided, for Franck: the next arm. A proposal in the same shape as
this one: more train wordings for each comparison, same two seeds, with a
prediction per val comparison wording at each epoch.
