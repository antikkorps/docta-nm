# relation-clauses: ten more clauses per relation (2026-12-20)

## Where it comes from

Read links a phrase of the question to a phrase of the sentence. On a
pairing it never saw (val's "{s} sits in {o}." under "Which city is the
seat of {s}?") it reads right on some seeds and not on others
(experiments/question-grammar). Hiding words in training removes the
weakness at any share, and makes a comparison fall on two cores of ten
(experiments/hidden-words): it breaks the pairing by taking words away,
some of which a comparison needs. Franck, 2026-12-20: leave it aside, raise
the grammar and the vocabulary.

## Hypothesis

If the weakness is a learnt pairing, making the pairings many and rare in
the data removes it without taking any word away: with twenty clauses per
relation instead of ten, drawn so that each is as frequent as any other,
a core can no longer lean on which clause goes with which question, and
reads the subject and the kind of value asked.

## Arm

One change against the question-grammar arm (qg-1): `--clause-weight
0.25` at generation (worldgen's `more_clauses`), everything else as qg-1,
the ten leads and six closes included (the twenty forms are the next
step, not this one). Read as qg-1: all training data, `--overlap`, 3
epochs, date roles, asked role, seeds 3 and 4, the two where the reference
reads the seat worst; code: branch `relation-clauses-arm`, commit 813eeaf
(the two relation-clauses commits on `read-hidden-words`); each epoch's core is kept (`keep_epochs.py`, which
changes nothing to the training). References: qg-1's seed 3 and
hide-1's reference seed 4, same recipe on qg-1's data.

The names a clause's word could spell are excluded when the clauses are
on, so some worlds differ from qg-1's; and val writes its added clause in
a share of its sentences. So the cores are compared on qg-1's val, which
neither arm's training saw and which no added clause wrote; the new val
measures the added clause.

Measures: `question-grammar/by_sentence.py` (the seat by source sentence),
`by_wording.py` (each clause asked bare, on any val), `by_clause.py`
(sentences written by val's added clause; calibrated before the runs: none
found on qg-1's val, and counted on the new val before any training).

## Predictions, written before the data are built

On qg-1's val:

- **R1.** The seat where the source does not echo the question (349
  examples), kept core: 97 or above on both seeds (reference 86.2 and
  79.4).
- **R2.** The lowest bare one-hop wording, at epochs 2 and 3: 90 or above
  on both seeds (reference 82.0, 86.9 and 76.9, 83.3).
- **R3.** No comparison asked bare is under 95 at epochs 2 and 3 (what
  hidden words cost; the reference's lowest is 99.2 on these two seeds).
- **R4.** The kept core's exact answer over all bare questions is not
  under the reference's by more than 0.5 point.

On the new val:

- **R5.** Where val's added clause states the fact, the arm's kept cores
  read at 90 or above for each of the nine relations, on both seeds. The
  reference cores are read on the same examples, with no prediction: they
  never saw the added clauses' words, so their rate is what the words
  alone are worth.

## What follows

- R1 to R5 hold: the arm is run on five seeds; if it holds there, the
  clauses enter the recipe and the twenty forms are added in the next arm.
- R1 or R2 missed: more clauses do not remove the pairing at this share;
  read by sentence and by epoch, then the share (0.5) or the number of
  clauses, one at a time.
- R3 or R4 missed: the clauses cost elsewhere; read by wording which
  clause and why before anything else.
- R5 missed for a relation: its added clause for val is read by words the
  core knows too little; read which, before judging the others.

## Reading (2026-12-20)

Run rc-1, code 813eeaf. Seed 3 kept epoch 3, seed 4 kept epoch 2.

A fault in the measures was found on the first reading and fixed before
this one: `by_clause.py` and `by_wording.py` read a chain's first hop with
the answer head, so every such example counted as wrong. They now read it
with the bridge head, as training does, and `by_clause.py` splits its rows
by head. Check: the first hops read at 98 to 100, as the training log
says. The rows the predictions name (questions asked bare in one hop,
comparisons, final answers) were not touched by the fault.

| | seed 3 | seed 4 | |
|---|---|---|---|
| R1 seat, no echo (ref 86.2, 79.4) | 94.6 | 99.4 | missed on seed 3 |
| R2 lowest one-hop wording, epochs 2 / 3 | 41.0 / 38.0 | 95.2 / 79.4 | missed |
| R3 lowest comparison, epochs 2 / 3 | 77.6 / 87.3 | 99.2 / 99.2 | missed on seed 3 |
| R4 all bare questions, arm − reference | 84.6 − 86.9 | 88.0 − 87.1 | missed on seed 3 |

R5, final answers where val's added clause states the fact (arm, with the
reference in brackets):

| relation | seed 3 | seed 4 |
|---|---|---|
| founded_in | 82.8 (33.5) | 74.9 (65.4) |
| population | 89.1 (38.5) | 90.2 (57.2) |
| based_in | 84.3 (95.6) | 99.4 (91.8) |
| born_in | 99.3 (98.3) | 99.2 (99.5) |
| lives_in | 99.2 (96.0) | 98.0 (94.4) |
| member_of | 21.5 (98.3) | 94.0 (62.2) |
| elevation | 84.7 (83.4) | 86.7 (87.7) |
| members | 75.8 (83.6) | 88.0 (78.1) |
| height | 100.0 (100.0) | 100.0 (100.0) |

R5 is missed: six relations under 90 on seed 3, three on seed 4.

What the wordings say:

- The lowest wording of seed 3 is a question, not a sentence: "What is the
  guild of {s}?", the question wording held for val, at 38.0 where its
  reference reads 99.1. The sentence does not matter: on the new val the
  arm reads this question at 26.8 over ordinary sentences and at 21.5 where
  "{s} serves {o}." states the fact; rewriting that sentence with a seen
  clause ("serves in", "answers to", "is part of") leaves it at 24. The
  core answers a number, often the member count of the right guild.
- Seed 3 also loses "which lies higher" (77.6, 87.3; reference 99.7) and
  "which has more members" at epoch 3 (94.1).
- Seed 4 reads the seat at 98.1 at epoch 2 and 79.4 at epoch 3; the kept
  core is the epoch-2 one.

So the added clauses help where they were aimed (the seat on both seeds,
founded_in and population on the held clause), and the weakness is not
removed: a wording never seen in training, question or sentence, is still
read right on one seed or epoch and wrong on another, and it now shows on
other wordings. The hypothesis is not supported as written.
