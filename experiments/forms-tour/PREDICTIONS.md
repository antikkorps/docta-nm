# forms-tour: the question forms, clauses, noun questions and the net, whole

Written 2026-12-21 11:09, before the data of this tour is checked and before any
core of it is trained. Code: `dev` once the net (PR #209, `subject-net`
at eb2b005) and the recipe (`tour-recipe`) are merged; the commit is named
in the launch note below.

## Why

Since the what-names tour, six generation options and two Read options
were played on arms, Read alone, two seeds each: day and month questions,
three more question wordings, comparison wordings, question forms, ten
more clauses per relation, questions built from a lead and a noun; date
roles and the asked-option role. The Evaluate core has seen none of them.
And the loop gained a net (core_net), measured on the what-names cores
only. A full tour plays all of it together: every core retrained on five
seeds, the loop on `test` and `val`.

## The recipe

`recipes/loop.toml` of the what-names tour, plus at generation
`--date-part-weight 0.5 --question-weight 0.5 --comparison-weight 0.5
--question-form-weight 0.5 --clause-weight 0.25 --noun-weight 0.5`, and
for Read `--date-roles --asked-role`: to the letter what the last arm
(noun-questions) trained on. Read keeps three epochs. The loop reports
core_read, core_bridge and core_net side by side.

## What it is read against

The what-names tour, and the net measured on its cores (medians, 5 seeds):

| | chain | retrieve | overall | abstention F1 |
|---|---|---|---|---|
| `val` core_read | 24.6 | 82.8 | 63.8 | 79.7 |
| `val` core_bridge | 46.7 | 80.1 | 69.9 | 79.2 |
| `val` core_net (before the pronoun tie) | 74.9 | 80.1 | 77.3 | 84.7 |
| `test` core_read | 77.2 | 88.8 | 81.6 | 84.6 |
| `test` core_net (before the pronoun tie) | 71.9 | 85.9 | 79.3 | 83.9 |

Checked once the worlds were generated: `val` is not the what-names
tour's `val`: 11,390 of its sources and 9,506 of its 19,026 questions are
written otherwise (the added clauses; the leads and closers of the question
forms, "Answer briefly: ..., I wonder?").
The table above is on other questions: the tour is read against it as a
level, and core_bridge against core_net inside the tour as the measure of
the net. Against the last arm (nq-1), sources are the same to the byte and
one question in two draws another lead or closer (the reviewed merge moved
the draws): the same recipe, not the same file.

## Rule

The recipe stays the loop of record if, medians over five seeds, core_net
on `val` and on `test` has an overall accuracy not more than 1 point
under the table above and an abstention F1 not more than 2 points under.
If not, the recipe goes back to the what-names one and the fall is
diagnosed by family before anything else.

What decides the next step on chains: among the answerable `val` chains,
the share that search the bridge, read it, and end as not found with no
warning (the Evaluate core never says enough: 9.3 % on seed 1 of the
what-names cores). If it does not fall under 6 % (median), more question
forms did not give the Evaluate core the link wordings it lacks, and the
next step is vocabulary drawn from real text.

## Predictions (odds)

1. `val` chain accuracy, core_net ≥ 75. 65 %
2. `val` chain accuracy, core_net ≥ core_bridge + 20 points. 80 %
3. The share above falls under 6 %. 40 %
4. `val` abstention F1, core_net ≥ 83. 70 %
5. `val` retrieve accuracy, core_net ≥ 84 (the Read cores of the arms
   read `val`'s one-hop questions far better than the what-names ones
   off the loop). 65 %
6. `test` chain accuracy, core_net ≥ 70. 65 %
7. `test` overall accuracy, core_net ≥ 79. 60 %
8. Unanswerable two-hop questions answered by core_net: fewer than by
   core_bridge on at least four seeds of five, `val` and `test`. 80 %
9. The rule holds. 70 %

`ood` is not in the tour's splits; reading it is a separate decision.

## Launch note

Launched 2026-12-21 13:01 from `dev` at ce5feaf (the net, the recipe and
these protocols merged), root `runs/forms-1`, the pipeline's own database.

## `ood`, read once

Decided at launch: `ood` is read too. Not by the recipe (its splits stay
`test` and `val`): once the tour is read on `val` and `test`, the loop is
run once on `ood` with the tour's kept cores, five seeds, the three read
models side by side. Nothing is tuned between the two readings, and
nothing after on what `ood` shows: it is the measure of generalisation,
reported next to `test`.

Written before any core of the tour exists. `ood` holds out its sentence,
question and link wordings and its chain combinations; core_net reads no
link wording, core_read does.

Predictions (odds), medians over five seeds:

- O1. `ood` chain accuracy, core_net above core_read. 75 %
- O2. `ood` chain accuracy, core_net ≥ 30. 45 %
- O3. `ood` abstention F1, core_net not under core_bridge. 75 %
- O4. `ood` overall accuracy, core_net above core_read. 65 %

### Reading of `ood` (2026-12-23)

Run once, code ce5feaf, the tour's kept cores, `--confront read`; seeds 1 to
3 on the Mac, 4 and 5 on the Ryzen, ended 01:47. Nothing was tuned on it.
Medians over five seeds, the range in brackets.

| `ood` | chain | retrieve | overall | abstention F1 |
|---|---|---|---|---|
| core_read | 22.8 (14.4–23.8) | 85.7 (84.8–90.2) | 62.8 (61.4–63.4) | 78.7 (78.0–79.6) |
| core_bridge | 43.1 (21.4–47.0) | 82.1 (81.1–86.5) | 68.7 (62.5–69.5) | 78.1 (77.1–78.8) |
| core_net | 60.8 (36.6–67.5) | 82.2 (81.3–86.7) | 75.0 (67.6–76.3) | 81.0 (80.2–82.6) |

Traps right: 77.5, 77.3, 77.3. Comparisons: 80.2 for the three.

- O1. Held: 60.8 against 22.8, on five seeds of five.
- O2. Held: 60.8, and every seed is over 30 (the lowest, seed 3, is 36.6).
- O3. Held: 81.0 against 78.1, on five seeds of five.
- O4. Held: 75.0 against 62.8, on five seeds of five.

On wordings and chain combinations no core saw, core_net keeps 60.8 % of
the chains where it has 76.1 on `test`; core_read, which reads link
wordings, falls from 76.6 to 22.8. Seed 3 is the weak one for the two
models that dig (36.6 and 21.4).

The weakness of prediction 8 is on `ood` too: core_net answers more
unanswerable two-hop questions than core_bridge on five seeds of five
(406, 462, 626, 321, 480 of 1,967 against 224, 213, 538, 249, 258;
`blocks.py`). It is what `experiments/narrow-judged` treats; `ood` is read
a second time only for the loop that comes out of it, with its own
predictions written first.

## Reading (2026-12-22)

The tour ended 2026-12-22 14:02, nothing failed, nothing skipped. Medians
over five seeds, the range in brackets.

| | chain | retrieve | overall | abstention F1 |
|---|---|---|---|---|
| `val` core_read | 25.2 (24.7–27.8) | 87.9 (82.4–90.5) | 65.8 (63.5–66.2) | 80.1 (77.6–80.6) |
| `val` core_bridge | 49.3 (48.1–51.5) | 84.9 (79.5–87.1) | 72.3 (70.5–73.2) | 79.5 (77.7–79.8) |
| `val` core_net | 77.4 (71.9–80.4) | 85.1 (79.5–87.1) | 81.0 (79.0–82.5) | 84.8 (82.6–85.5) |
| `test` core_read | 76.6 (67.0–79.2) | 87.1 (82.4–88.9) | 80.7 (76.0–82.3) | 84.1 (81.8–84.9) |
| `test` core_bridge | 52.8 (49.6–53.9) | 84.1 (79.8–86.1) | 72.9 (68.8–73.4) | 78.9 (78.0–79.2) |
| `test` core_net | 76.1 (69.6–77.9) | 84.1 (79.8–86.1) | 80.7 (75.4–81.0) | 83.9 (81.8–84.1) |

**The rule holds.** core_net, `val`: overall 81.0 against a floor of 76.3,
abstention F1 84.8 against 82.7. `test`: 80.7 against 78.3, 83.9 against
81.9. The recipe stays the loop of record. On `test`, core_net now equals
core_read overall (80.7 both) without reading a link wording; it was 2.3
points under on the what-names cores.

Predictions:

1. Held: `val` chain, core_net 77.4.
2. Held: 77.4 against 49.3 for core_bridge.
3. Held, barely: 5.8 % (see below).
4. Held: 84.8.
5. Held: 85.1.
6. Held: 76.1.
7. Held: 80.7.
8. **Missed**, and by the wrong sign on `val`: core_net answers more
   unanswerable two-hop questions than core_bridge on five seeds of five
   (see below). On `test`, fewer on three seeds of five.
9. Held.

### The answerable chains that end as not found

Counted from the traces by `blocks.py` (ground truth only labels the rows).
Calibrated first on the traces the 9.3 % came from (the what-names cores,
`val` seed 1): it gives the same 389 chains.

core_net, share of the answerable chains, seeds 1 to 5, then the median:

| | `val` | `test` |
|---|---|---|
| dug, never enough | 2.5, 9.9, 6.2, 5.4, 5.8: **5.8** | 4.4, 6.6, 6.3, 11.4, 4.7: 6.3 |
| no name searched | 7.4, 7.5, 6.4, 8.3, 5.5: 7.4 | 3.3, 4.5, 3.5, 3.7, 3.0: 3.5 |
| dug, a warning, not found | 5.5, 5.6, 4.7, 9.4, 3.2: 5.5 | 7.8, 9.3, 8.5, 11.4, 5.8: 8.5 |

The block that decides the next step is under 6 % on `val`, so the rule
written above sends the next step away from vocabulary for the Evaluate
core. It is read with two cautions: the margin is 0.2 point, and the
reference was one seed where this tour shows the block moving from 2.5 to
9.9 between seeds. What can be said: more question forms did give the
Evaluate core link wordings it lacked (the same seed 1 went from 9.3 to
2.5), not evenly across seeds. The three blocks are now of the same size;
none holds most of what is left.

### Unanswerable two-hop questions answered

Of 2,125 on `val` and 1,931 on `test`, seeds 1 to 5, then the median:

| | `val` | `test` |
|---|---|---|
| core_bridge | 139, 55, 95, 91, 105: 95 (4.5 %) | 174, 149, 150, 107, 164: 150 (7.8 %) |
| core_net | 356, 137, 204, 103, 240: 204 (9.6 %) | 143, 224, 94, 68, 203: 143 (7.4 %) |

Split by the path that answered: without a warning, core_net answers fewer
than core_bridge on every seed and both splits (`val` seed 1: 84 against
139). What it adds comes after a warning: the net warns, the core reads
again about the bridge, and the Evaluate core accepts that second reading
(`val` seed 1: 272 of the 356). The net's abstention F1 is 5 points over
core_bridge's all the same, because it is the answerable chains no longer
refused that lift it, not better abstention on these questions.

This is a weakness of the loop of record: the judgment of the second
reading lets through answers no source supports. It is treated next, with
a diagnosis on these traces before any change. The second judgment
(054bacc, measured on these cores in `experiments/subject-net`) can only
add acceptances; its rule caps what it may add here.

### Diagnosis of prediction 8 (same day)

On the traces, ground truth only labelling the rows.

What is stated. Of the unanswerable two-hop questions core_net answers
after a warning on `val`, the answer is a fact of the bridge it pointed, and
that bridge is the true one: 258 of 272 on seed 1, 110 of 124 on seed 2, 33
of 43 on seed 4. The core finds the right entity and states another of its
numbers: the population is asked and no source gives it, the founding year
is stated (113 times on seed 1); the founding year is asked, the number of
members is stated (71 times on seed 2). Which pair is confused changes with
the seed.

Where it was strict before. Unanswerable questions answered, medians, the
what-names cores (second measure) → this tour:

| | one hop | two hops |
|---|---|---|
| `val` core_bridge | 1.5 → 2.3 | 1.9 → 4.5 |
| `val` core_net | 1.5 → 2.4 | 1.4 → 9.6 |
| `test` core_bridge | 5.1 → 6.6 | 8.3 → 7.8 |
| `test` core_net | 5.1 → 6.7 | 4.9 → 7.4 |

One hop hardly moves; the rise is in the net's second reading.

Which core. `narrow.py`, on 400 warned questions of each kind (`val` seed 1,
this tour's traces), gives the same excerpts to the two Evaluate cores of
seed 1: the sentences naming the bridge, its link included, what the loop
hands the core after a second reading.

| Evaluate core | answerable: enough | no source answers: enough |
|---|---|---|
| the what-names tour's | 203 | 1 |
| this tour's | 314 | 130 |

This tour's Evaluate core accepts far more of these narrow readings, the
right ones and the unsupported ones alike. Neither core was ever trained on
such excerpts: a bridge's sentences and its link, with no other source
around. The what-names cores happened to be strict there; these are not.

What it calls for: Evaluate examples of that shape in its training data,
of both labels (the bridge's sentences state the asked fact, or state its
other facts only), measured off the loop with `narrow.py` before a tour.
The loop's rule on unanswerable two-hop questions is then read again.
