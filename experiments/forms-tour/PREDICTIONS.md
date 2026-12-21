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
