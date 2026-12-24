# The loop through a Sourcier store

## Why

Consult asks Postgres for a world's sources. Sourcier is the project's own
program for reading pages and folders into a store of passages and asking
it; the same loop should run on such a store, so that a site, a folder of
texts or a folder of notes can be read by the cores as they are, with no
retraining. The change is in the search only: a model still sees
`source_id`, `title`, `body` and `reliability`.

Code: branch `sourcier-junction` (on `compare-names`), commit 64d50e3:
`docta_orchestrator.sourcier`, `run_core --sourcier`, and the scripts of
this folder.

## What differs

Postgres ranks a source by the weight of the question's words it holds,
present or not, title included. Sourcier ranks a passage by its text, with
the frequency of a word and the length of the passage; the title is not
part of the text. A source is written as one file, read as one passage
(`--passage-bytes 400`), named and weighed in `sources.json` as `search()`
gives them.

## Measure before the run (no model)

`recall.py`, 150 worlds of `val`, 900 answerable questions, five hits,
the question asked once: every required source among the five.

| | questions | Postgres | Sourcier | same first hit |
|---|---|---|---|---|
| retrieve | 303 | 97.0 | 96.0 | 77.6 |
| compare | 304 | 82.2 | 83.6 | 70.4 |
| chain | 293 | 56.0 | 52.9 | 70.0 |
| all | 900 | 78.7 | 77.8 | 72.7 |

## What runs

The loop on `val`, five seeds, with the cores and code of the reference
and `--sourcier` in place of the database. Reference: the same code on
Postgres (`compare-names`, read on 2026-12-24): core_net overall 89.3,
abstention F1 91.4, chains 84.7, retrieve 87.1, comparisons 96.6, traps
80.8.

## Rule

The junction costs nothing if, core_net, medians of five seeds: overall is
not more than 1.0 point under the reference, and no shape (chains,
retrieve, comparisons) nor the traps loses more than 2.5. If it holds, the
change goes to a pull request and the same run is the base for real
texts. If not, the loss is traced to its stage (what the search returned,
what Evaluate judged) before anything else. `test` and `ood` are not read
here.

## Predictions (odds)

1. Overall, median at 88.3 or more. 65 %
2. Retrieve, median at 85.6 or more. 70 %
3. Chains, median at 82.2 or more. 55 %
4. Comparisons, median at 95.1 or more. 65 %
5. Traps, median at 78.8 or more. 50 %: short trap sources change rank.
6. Abstention F1, median at 90.4 or more. 65 %
7. The rule holds. 45 %

## Reading (2026-12-24, `val`, five seeds)

core_net, medians, then seeds 1 to 5.

| | Postgres | Sourcier | change |
|---|---|---|---|
| overall | 89.3 | 88.9 (88.9 87.1 88.9 89.7 90.0) | -0.3 |
| abstention F1 | 91.4 | 90.9 (90.4 88.8 90.9 91.0 91.1) | -0.4 |
| chains | 84.7 | 83.2 (81.8 84.9 83.1 83.2 84.8) | -1.5 |
| retrieve | 87.1 | 87.7 (87.2 87.7 89.1 89.5 87.1) | +0.7 |
| comparisons | 96.6 | 96.4 (97.7 88.6 94.5 96.4 98.2) | -0.2 |
| traps | 80.8 | 85.6 (84.8 85.6 87.3 87.4 84.6) | +4.7 |

The rule holds: overall loses 0.3 for 1.0 allowed, and the largest loss of
a shape is 1.5 on chains for 2.5 allowed. The seven predictions hold.

Two things the medians hide.

- Chains lose on every seed (0.4 to 1.5): the no-model measure showed it
  before the run (56.0 to 52.9 of first-search recall).
- The traps do not move as one. False consensus goes from 68.5 to 80.5
  (fooled 25.1 to 17.5): Sourcier gives one hit per identical text, so the
  copies of a false claim reach Confront once. Contradiction goes from
  94.0 to 91.3 (fooled 4.1 to 5.7), a loss the rule on all traps does not
  see. Prediction 5 expected a risk on traps and named the wrong cause.

Decision by the rule: the change goes to a pull request, and this run is
the base for real texts. The loss on contradictions is kept as a known
weakness to trace when the ranking is next touched.
