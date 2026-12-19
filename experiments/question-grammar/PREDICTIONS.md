# Question grammar, first arm: questions said in forms

Written before the data are built (2026-12-19). Design:
`docs/design-question-grammar.md`.

## Where it stands

With the asked-option role (`experiments/asked-role`), val's comparisons
hold from the first epoch. What still moves is a plain question in a wording
never read. Lowest of val's nine one-hop wordings, exact answer, epochs 1,
2, 3 (the wording is the seat's, "_ city is the seat of _?", except where
said):

| seed | epoch 1 | epoch 2 | epoch 3 |
|---|---|---|---|
| 2 | 94.2 (members) | 77.2 | 87.1 |
| 3 | 97.0 (members) | 82.5 | 88.0 |

## Hypothesis

A core that read each question in a handful of sentences knows the
sentences. Said in forms (a lead, a close, or both, around the same
clause), the same clauses are read in some seventy surroundings each; what
the core learns of a question should hold less to its exact sentence, and
an unseen clause should be read more steadily.

What may defeat it: a form varies what stands around the clause, not the
clause; val's clause stays one sentence never read.

## Arm

- Code: the `question-grammar` stack (forms, sealed forms, rules, twins).
- Data: the recipe of `comparison-wordings` (cw-1) plus
  `--question-form-weight 0.5`. Checked before training: no source moves in
  any split; in every split only questions' `text` and `template` move,
  for 45 to 55 % of them.
- Read: date roles and asked-option role, seeds 2 and 3, three epochs, as
  the reference (role-1).
- val: half of its questions stay bare, the very questions of the
  reference; the other half are said in a seen form or in one holding
  val's own lead or close.

## G0, on the data, before any training

`reach.py`: per primitive, no lead and no close reaches Read's examples
more than 5 points under the bare questions. Missed: no training; the form
is read with `reach_proxy.py`'s method and reworded.

Calibrated on a made-up case: even shares pass; one close 20 points under
fails.

## Predictions, read with `by_form.py`

Calibrated on role-1, where every val question is bare: it gives the logged
rates (the seat 87.1 at epoch 3 of seed 2).

- **G1.** val's bare one-hop questions: the lowest of the nine wordings is
  at least 90 at epochs 2 and 3, on both seeds.
- **G2.** At epoch 3, for each of the nine one-hop wordings and each of the
  six comparisons, val's questions said in a seen form are within 5 points
  of the bare ones, on both seeds.
- **G3.** At epoch 3, the same for the questions holding val's own lead or
  close, against those said in a seen form.
- **G4.** val's six comparisons, bare: at least 95 at epochs 2 and 3, on
  both seeds (the reference's lowest there: 97.7); the same said in a seen
  form: the role still holds with a close before the option.

Reported, not predicted: val exact answer on its bare half against the
reference; the two-hop wordings (34.9 to 86.0 at epoch 3 of seed 2 in the
reference: the chains' own work).

## What follows

- G1 to G4 held: the option goes to the loop of record and the full tour
  is proposed to Franck.
- G1 missed, the others held: forms are read but do not steady an unseen
  clause; the next step varies the clause itself (its parts drawn and
  joined, as the sentence grammar does), in the same design.
- G2 or G3 missed: a form is not read as said around its clause; read by
  form before anything else.
- G4 missed: the close and the asked option interfere; read with
  `comparison-wordings/diagnose.py`.

No full tour while a prediction is missed.

## G0 read (2026-12-19 18:47)

Data built from 19c940f. In every split 50.0 to 50.3 % of the questions are
said in a form and nothing else moved.

**G0 held.** Share of train's answerable questions reaching Read's
examples, bare against the lowest and the highest form:

| primitive | bare | lowest form | highest form |
|---|---|---|---|
| retrieve | 81.2 | 78.4 (", kindly?") | 81.7 |
| chain | 97.3 | 96.8 | 98.0 |
| compare | 82.6 | 79.5 ("Simply answer: ") | 83.2 |

The largest gap is 3.1 points, under the floor of 5. On comparisons twelve
forms of sixteen sit under the bare questions, by 0.1 to 3.1 points: small,
on one side more often than not, and noted for the search's own work.

What the absolute shares mean (asked by Franck, read the same evening): the
one-hop share counts the questions with a trap, 17.8 % of them, which Read
never receives (weighing a trap is Confront's step). Without them a one-hop
question reaches Read 98.5 times in 100, a chain 97.3. A comparison's 82.1
is the search's own limit: the excerpts of both options are needed, and
17.9 % are labelled not enough. G0 compares each form with the bare
questions of its primitive, so its reading stands.

## Reading (2026-12-19 20:29)

Arm run from 19c940f, seeds 2 and 3, three epochs. Reference: role-1 (the
same recipe without the forms).

**G1 missed.** Lowest of val's nine bare one-hop wordings (the seat's
except where said):

| seed | epoch 2 | epoch 3 | reference, epochs 2 and 3 |
|---|---|---|---|
| 2 | 94.1 (birth year) | 98.1 | 77.2, 87.1 |
| 3 | 82.0 | 86.9 | 82.5, 88.0 |

Held on seed 2, missed on seed 3, where the seat reads as it did without
the forms. The seat, bare, over the three epochs: 88.0, 99.3, 98.1 on seed
2; 92.9, 82.0, 86.9 on seed 3.

**G2 held.** Epoch 3, seen forms against bare, fifteen wordings: the
largest gap under the bare questions is 1.3 points on seed 2 and 1.0 on
seed 3; on the seat the seen forms are 1.1 under on seed 2 and 3.6 over on
seed 3.

**G3 missed on one cell of thirty.** Epoch 3, val's own forms against the
seen ones: the seat on seed 2, 89.7 against 97.0 (39 questions, four
wrong). Every other cell is within 2.6 points; the seat on seed 3 is 0.8
under.

**G4 held.** val's six comparisons at epochs 2 and 3: bare 98.8 to 100.0,
seen forms 98.9 to 100.0, on both seeds.

Reported, not predicted:

- val exact answer, all of val, epochs 1, 2, 3: seed 2 83.5, 86.9, 87.6;
  seed 3 83.3, 84.5, 85.7 (reference, on a val wholly bare: 86.1, 86.0,
  86.7 and 86.5, 86.5, 87.1).
- Epoch 1 is lower than the reference on some wordings: the guild 49.2 on
  seed 2 (bare), "lies higher" 87.6 on seed 3. Both are above 98 from
  epoch 2.
- A form is read as said around its clause: where a clause is read, it is
  read bare, in a seen form and in a form never read alike.

What follows, as written: forms are read, and do not steady an unseen
clause on every seed. No tour. Next: what the seat's wrong answers are,
then the clause itself varied.

## Diagnosis of the seat (2026-12-19, after the reading)

`wrong.py`, seed 3's kept core, val's seat wording ("Which city is the
seat of X?", 474 examples, 55 wrong): 51 of the 55 words read stand in a
sentence that does not name the subject: another guild's name (24),
another guild's seat (14), a person's home (9).

`by_sentence.py` sorts the same examples by how val's sources state the
fact. They state it two ways: "Y ... is the seat of X" (the question's own
word again) and "X ... sits in Y" (none of its words).

| core | "is the seat of X" (n=101) | "X sits in Y" (n=349) |
|---|---|---|
| forms, seed 2 | 100.0 | 100.0 |
| forms, seed 3 | 100.0 | 86.2 |
| role, no form, seed 2 | 100.0 | 87.4 |
| role, no form, seed 3 | 100.0 | 87.4 |
| no role, no form, seeds 1 to 5 | 100.0 on each | 99.1, 95.1, 78.5, 86.5, 73.6 |

Nine cores of nine read the sentence that echoes the question; what moves
from seed to seed and from epoch to epoch is the sentence that does not.
val's other one-hop wordings that named a low score (the guild, the home)
are always stated with the question's word again, and are read at 100.0
where a sentence names both.

Train does not lack sentences without an echo (72 % of its seat questions,
76 % of its population questions). But there the question's phrase and the
sentence's phrase are both seen, a few of each per predicate, and can be
learnt as pairs. On val both are new: "is the seat of" and "sits in" were
never read together or apart, and only the subject and the kind asked (a
city) lead to the answer. Some seeds learn that way of reading, some do
not.

So the weakness left is not in how a question is said. It is reading a
fact whose relation is worded in a way never met, by the subject and the
kind asked alone.

Also seen, smaller: when no sentence names both the subject and the answer
(a pronoun, 24 examples), 29 to 71 % are read.
