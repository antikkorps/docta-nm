# Hidden words: reading a fact whose wording does not help

Written before any code is run (2026-12-19 evening).

## Diagnosis

`experiments/question-grammar`, "Diagnosis of the seat": on nine cores of
nine, val's seat question is read at 100 % where the source says the
question's word again ("Y is the seat of X") and at 73.6 to 100 % where it
says none ("X sits in Y"). The wrong word is read in a sentence that does
not name the subject (51 of 55 on one core). Train holds many sentences
without an echo, but there the question's phrase and the sentence's are
seen ones, a few per predicate, and can be learnt as pairs.

## Hypothesis

A core that pairs phrases has nothing to pair on a wording never met. What
still leads to the answer is the subject, and what is asked. A core made to
answer, in training, with the words of a sentence hidden from it must learn
that way of reading; it should then read "X sits in Y" on every seed.

What may defeat it: with the words hidden the fact asked can no longer be
told from another fact about the same subject, and the target becomes
noise; the core may also learn to read hidden words and nothing else.

## Arms

Read on the data of `question-grammar` (qg-1, forms on), date roles and
asked-option role, seeds 2 and 3, three epochs. Reference: qg-1's own
cores. One option changes, in training only; val is read whole, as always.

- **H-words**: in each excerpt body, every plain word (not a name, a
  number, a role or a mark) is read as unknown with probability 0.2, drawn
  again each time the example is seen.
- **H-sentences**: in each excerpt body, every sentence has all its plain
  words read as unknown with probability 0.25.

The question and the titles are left as written. The two arms run one
after the other; neither value was tuned.

## Predictions, the same for each arm, read with `question-grammar/by_sentence.py` and `by_form.py`

- **H1.** Kept cores: val's seat question where the source does not echo it
  ("X sits in Y", 349 examples) is read at 97 % at least, on both seeds
  (reference: 100.0 and 86.2).
- **H2.** val's bare one-hop questions: the lowest of the nine wordings is
  at least 90 at epochs 2 and 3, on both seeds (reference: 94.1, 98.1 and
  82.0, 86.9).
- **H3.** Nothing is paid elsewhere: at epoch 3, each of the nine one-hop
  wordings and of the six comparisons, bare, is within 2 points of the
  reference or above it, on both seeds; the seat aside.

Reported, not predicted: val exact answer; the two-hop wordings; the
examples where no sentence names both the subject and the answer.

## What follows

- An arm holds H1 to H3: it is run on five seeds; if it holds there, the
  option is proposed for Read's recipe with the forms, and the full tour
  to Franck.
- Both miss H1: hiding words does not teach that way of reading; the next
  lever is in the data (relation phrases many and rare, so that pairs
  cannot be learnt), which is the vocabulary track.
- H1 held and H3 missed: the share is too high; read by wording before
  another run.

## Reading: H-words (0.2), seeds 2 and 3

Kept cores are epoch 3 on both seeds. Val's exact answer: 87.2 and 87.4
(reference 87.6 and 85.7).

- **H1 held.** The seat where the source does not echo the question
  (349 examples): 100.0 and 100.0 (reference 100.0 and 86.2).
- **H2 held.** Lowest bare one-hop wording at epochs 2 and 3: 99.3 and
  99.3 on seed 2; 92.2 (the guild) and 97.9 on seed 3 (reference 94.1,
  98.1 and 82.0, 86.9).
- **H3 missed on one cell of thirty.** Seed 3, the home: 97.9 against
  100.0 (380 examples), 2.1 points under. Every other cell is within
  1.6 points or above; the largest gains are the seat on seed 3 (86.9 to
  98.5) and the inhabitants on seed 3 (97.5 to 100.0).

Read by wording, as written for this case. On seed 3 the loss sits in the
sentences where no sentence names both the subject and the answer (a
pronoun carries the subject): the home 90.4 to 78.8 (52 examples), the
guild 92.6 to 75.9 (54). Where a sentence names both, the home stays at
98.6 and 100.0, the guild at 99.6 and 100.0. The same family moves the
other way elsewhere (the seat: 41.7 to 87.5 on seed 2, 70.8 to 75.0 on
seed 3; 24 examples), so it swings with the seed, with or without hidden
words. It was already the weakest family before this arm.

What this says: hiding words steadies the reading of an unseen relation
phrase, which was the weakness treated. It does not steady the pronoun
sentences, which are a separate weakness with its own treatment to
design.

A closer look at that family (the guild, seed 3, 54 examples): the
sentences that open with the pronoun ("She can be listed with G as the
guild", "It ...") are read right, 19 of 20 with or without hidden words.
The wrong answers sit in the sentences that close with it ("G is guild to
her"): the core then reads another guild, stated in another excerpt by
the same phrase about someone else. The reference core reads these right
on most examples, the arm's core on few; on other seeds and wordings the
order is reversed. So the pronoun that closes a sentence, with the same
phrase nearby about another person, is the case to treat.

## Reading: H-sentences (0.25), seeds 2 and 3

Kept cores are epoch 3 on both seeds. Val's exact answer: 87.2 and 87.1.

- **H1 missed.** The seat where the source does not echo the question:
  98.6 and 96.3, for 97 asked on both seeds.
- **H2 missed.** Seed 3 at epoch 2: the guild at 60.9, the seat at 89.9.
  Seed 2 holds (97.3 and 97.4).
- **H3 held.** At epoch 3 every cell is within 1.1 points of the
  reference or above.

Hiding whole sentences helps the seat less than hiding words and leaves
the dips between epochs. The arm stops here.

## Five seeds: H-words (0.2)

No arm held H1 to H3 as written: H-words missed H3 by 0.1 point on one
cell of thirty, and the reading by wording puts that loss in the pronoun
family, which swings with the seed in the reference too. Lowering the
share is therefore not what the reading calls for; what is not known is
whether two seeds told the truth. So H-words is run on seeds 1, 4 and 5,
and the reference (same data, same recipe, nothing hidden) on the same
three, alternating, so that each seed has its pair. Five seeds in all
with seeds 2 and 3 above. Written before the runs:

- **F1.** The arm's kept core reads the seat where the source does not
  echo the question at 97 or above on each of the five seeds.
- **F2.** The arm's lowest bare one-hop wording is at 90 or above at
  epochs 2 and 3 on each seed.
- **F3.** At epoch 3, each of the nine one-hop wordings and the six
  comparisons, bare, is at 97 or above on each seed of the arm (the two
  seeds read gave 97.9 at the lowest).
- **F4.** The reference misses F1 or F2 on at least two of the five
  seeds; otherwise the arm treats what was rare.
- **F5.** The median of val's exact answer over five seeds is not lower
  in the arm than in the reference by more than 0.5 point.

The pronoun family (no sentence names both the subject and the answer) is
reported apart for the seat, the home and the guild, on each core, with
no prediction: it is the next weakness, and these ten cores are its
first measure.

What follows:

- F1 to F5 hold: hidden words at 0.2 is proposed for Read's recipe, and
  the full tour to Franck.
- F1 or F2 missed on a seed: the cause is read on that seed (by sentence,
  by epoch) before anything else.
- F3 missed only in cells where the pronoun family explains the loss:
  the option is still proposed, with that said, and the pronoun treatment
  comes first in line.
- F4 missed: the arm's gain is not shown; it is not proposed on this
  evidence.

## Reading: five seeds

Seeds 1 to 5; the reference of seeds 2 and 3 is the question-grammar
arm's (same data, same recipe).

| | s1 | s2 | s3 | s4 | s5 |
|---|---|---|---|---|---|
| Seat, source not echoing, kept core: arm | 96.0 | 100.0 | 100.0 | 98.3 | 100.0 |
| the same, reference | 90.8 | 100.0 | 86.2 | 79.4 | 83.4 |
| Lowest bare one-hop wording, epoch 2: arm | 93.3 | 99.3 | 92.2 | 97.3 | 93.7 |
| the same, reference | 75.3 | 94.1 | 82.0 | 76.9 | 88.8 |
| Lowest bare one-hop wording, epoch 3: arm | 97.9 | 99.3 | 97.9 | 98.9 | 98.4 |
| the same, reference | 94.8 | 98.1 | 86.9 | 83.3 | 87.6 |
| Val's exact answer, kept core: arm | 87.8 | 87.2 | 87.4 | 87.4 | 87.5 |
| the same, reference | 87.0 | 87.6 | 85.7 | 86.3 | 87.7 |
| Seat, no sentence names both (24): arm | 70.8 | 87.5 | 75.0 | 79.2 | 83.3 |
| the same, reference | 54.2 | 41.7 | 70.8 | 50.0 | 79.2 |

- **F1 missed on one seed of five.** Seed 1: 96.0 for 97 asked.
- **F2 held.** The lowest cell is 92.2.
- **F3 missed on one cell of seventy-five.** Seed 4, "which lies
  higher": 96.4. Every other cell is at 97.9 or above.
- **F4 held.** The reference misses F1 on four seeds of five and F2 on
  four.
- **F5 held.** Medians 87.4 (arm) and 87.0 (reference); the arm's five
  cores stand within 0.6 point of each other, the reference's within 2.0.

Seed 1, read as written for a missed F1. Its kept core is epoch 2 (val's
exactness 88.60 against 88.35 at epoch 3), and the seat as a whole is at
93.3 at epoch 2 and 99.3 at epoch 3: the miss is an epoch-2 state that
the keeping rule chose for a quarter of a point. What is read when wrong
also differs from the reference: the reference reads a fact of another
entity (24 of its 43 wrong answers: the wrong sentence); the arm reads
the subject's own name in 16 of its 21 (the right sentence, the wrong
name).

What this says. Hiding one plain word in five steadies the reading of a
relation phrase never seen with its question: the seat no longer depends
on the seed at epoch 3, and the scores of five seeds draw together. Two
things are left: the state at epoch 2, lower than at epoch 3 on four
seeds of five, which the keeping rule can pick; and the pronoun family,
better with hidden words on every seed for the seat but still between
70 and 88.

By the rule written before the runs, the option is not proposed as
having held everything: F1 and F3 each missed once. It is proposed to
Franck with that said, as the better recipe on this evidence.

## Dose: 0.1 and 0.3

Franck's question: hiding words also makes the reading harder; is the
option safe? Only one share was run. Two more, 0.1 and 0.3, on seeds 3
and 4 (the two where the reference reads the seat worst), same data and
recipe; their references and their 0.2 cores exist. Written before the
runs:

- **D1.** The seat where the source does not echo the question, kept
  core, rises with the share: at 0.1 it is at 90 or above on both seeds
  (reference 86.2 and 79.4; 0.2 gives 100.0 and 98.3); at 0.3 at 97 or
  above.
- **D2.** At 0.1 the lowest bare one-hop wording at epoch 2 is at 85 or
  above on both seeds (reference 82.0 and 76.9; 0.2 gives 92.2 and 97.3).
- **D3.** 0.3 starts to cost: val's exact answer at epoch 1 is under
  0.2's on both seeds (84.3 and 84.3), and the kept core's is not above
  0.2's (87.4 and 87.4).

What follows (Franck, 2026-12-20: "if it is not conclusive, we raise the
grammar and the vocabulary"):

- D1 to D3 hold: the effect follows the share as the diagnosis says; the
  share kept is the lowest one that holds the seat at 97 with no cell
  lost, and it is proposed to Franck with the curve.
- The curve is not ordered (0.1 no better than the reference, or 0.3
  under 0.2 on the seat, or the three shares apart by less than the seeds
  are): not conclusive. Hidden words are left aside and the work goes to
  the data: more question forms and more relation phrases.

Also read with it: seed 4 retrained at 0.2 with each epoch's core kept,
to see what "which lies higher" reads at epoch 3 (96.4 in the first run).
The graphics chip does not repeat a run exactly, so the cell may differ.

## Reading: seed 4 retrained, each epoch kept

The run did not repeat the first one (val's exactness 85.49, 88.14, 87.91
against 85.41, 88.21, 88.18), as expected from the graphics chip. "Which
lies higher" is not low this time: the lowest comparison at epoch 3 is
98.3. The 96.4 of the first run is therefore within what one seed gives
on two runs, and cannot be read further.

The seat where the source does not echo the question, by epoch: 86.0,
100.0, 98.9. Here epoch 2 is the best state for the seat, while val's
loss prefers epoch 3 (0.235 against 0.237). On seed 1 of the five-seed
run it was the reverse (epoch 3 better for the seat, and preferred by the
loss). So keeping the core by val's loss instead of val's exactness is
not supported: between epochs 2 and 3 the two measures differ by less
than two runs of one seed do.

## Reading: dose

The seat where the source does not echo the question, kept core:

| Share | s3 | s4 |
|---|---|---|
| 0 (reference) | 86.2 | 79.4 |
| 0.1 | 100.0 | 100.0 |
| 0.2 | 100.0 | 98.3 |
| 0.3 | 98.0 | 100.0 |

- **D1 held.** 0.1 gives 100.0 and 100.0; 0.3 gives 98.0 and 100.0.
- **D2 held.** At 0.1 the lowest bare one-hop wording at epoch 2 is 94.3
  and 98.5.
- **D3 missed.** At 0.3, val's exact answer at epoch 1 is under 0.2's on
  seed 3 (80.0 against 84.3) and over it on seed 4 (85.5 against 84.3).
  The kept cores are not above 0.2's (87.0 and 86.3 against 87.4 and
  87.4).

The curve is not ordered: every share reads the seat between 98 and 100,
and the shares differ by less than two runs of one seed do. So the dose
says nothing about the mechanism beyond "any hiding is enough for the
seat".

A cost that the predictions did not name, found by listing every
comparison under 95 after epoch 1, on all cores. With hidden words, "which
lies higher" falls on seed 4: 59.1 at epoch 3 at 0.1 (89.8 at epoch 2),
57.2 at epoch 2 at 0.3 (91.2 at epoch 3), 96.4 at epoch 3 in the first
0.2 run. Among the five references the lowest comparison after epoch 1 is
92.1; seed 4's reference reads that wording at 100.0 at epochs 2 and 3.
The rule that keeps the core avoided the fall at 0.1 (epoch 2 kept), not
at 0.3 (epoch 3 kept, 91.2). Two cores of ten with hidden words fall that
way, none of five without. The likely reason, not tested: a comparison
has to tell which of several numbers is the one asked, and the words that
say it ("metres", "elevation") are among those hidden.

By the rule written before the runs, this is not conclusive: the curve is
not ordered. With the cost on comparisons, hidden words are left aside
(the option stays in the code, off), and the work goes to the data: more
question forms and more relation phrases (Franck, 2026-12-20). What the
arms leave as knowledge: the seat's weakness is a learnt pairing of
phrases, since any means that breaks the pairing removes it.
