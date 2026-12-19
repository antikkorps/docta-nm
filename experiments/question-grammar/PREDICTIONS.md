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
