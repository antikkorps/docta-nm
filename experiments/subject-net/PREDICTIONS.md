# subject-net: a net under the answer of the loop

Written 2026-12-20 21:54, before the loop is run with the net. Decided by Franck the
same day: a deterministic check warns the core, the core reads again; the
code never answers.

## Why

On `val`, whose chains word their link in a held-out way, the last full
tour (what-names, five seeds, medians) reads:

| model | chain accuracy | chain false abstention |
|---|---|---|
| core_read (splits a chain by its seen wording) | 24.6 | 26.6 |
| core_bridge (no rule on the wording) | 46.7 | 50.0 |

Diagnosis on the Read examples of `val`: every wrong final answer of a
chain is the right relation said of another entity, while the bridge itself
is read right 99 % of the time. core_bridge already refuses an answer no
sentence ties to the subject; it then abstains.

## What changes

`core_net` is core_bridge with one more step. The Read core answers first.
Code checks that the answer is said in a sentence about the question's
subject, or about the bridge the core itself pointed at (a sentence that
names no one stays with the one before; no list of pronouns). If not: a
warning, written in the trace; the bridge is searched if only its link was
read; the core then reads again the sentences about that bridge alone, its
link left out, and the Evaluate core judges that second reading before it
is stated. No link wording is read. Code: branch `subject-net`, commit
e958ea1 (the second commit holds what an independent review of the first
found: a pronoun list that glued sentences about other entities, the link's
source not cited, the link read again, a second reading nobody judged).

## Calibration, before the loop (`probe.py`, no retraining)

The same rule on the Read examples of `val` (the excerpts already hold the
bridge's sentences; the Evaluate core's judgement is not played; ground
truth only scores). First reading → after the warning and the second
reading:

| Read core | chains (5,901) | one hop (6,226) |
|---|---|---|
| noun-questions s3 | 60.5 → 95.8 | 99.3 → 99.3 |
| noun-questions s4 | 59.9 → 95.5 | 99.1 → 99.0 |
| what-names s1 (older data than this val) | 57.2 → 92.5 | 66.2 → 67.0 |

It moves where it should and stays put where it should: on noun-questions
s3, 2,128 warnings on chains (first reading right in 0.7 % of them, second
in 98.6 %) and 20 warnings on one-hop questions. Left alone, unverified: the
512 chains (60 % right) whose link sentence names its subject by a pronoun,
so no bridge is tied to the subject. Three defects of the probe were found
and fixed before these numbers: a pronoun inside a sentence was not seen,
families were labelled by a missing bridge example, and the pronoun list
glued sentences that name their own subject.

Upper bound, not adopted: replacing the link in the question by the bridge,
the link found by a structural rule, reads 99 % of the final answers. It
would pass `ood` by a rule; it stays a bound.

## The measure

The loop on `val` and `test` of the what-names tour
(`/runs/what-1/data/worlds`), with that tour's cores (Evaluate epoch 8 and
Read, seeds 1 to 5, paired), `--confront read`, code e958ea1. One run
scores core_bridge and core_net on the same cores and the same searches, so
the only difference is the net. core_bridge must reproduce the tour's own
numbers within 1 point (the code moved since): if not, that is read first.
`ood` is not read.

## Rule

core_net replaces core_bridge in what a full tour reports if, on `val`,
medians over the five seeds: chain accuracy rises by 10 points or more,
overall accuracy does not fall, abstention F1 does not fall by more than 2
points, and chain accuracy is higher on at least four seeds of five. Both
scores stay reported side by side either way.

## Predictions (odds)

1. `val` chain accuracy, core_net ≥ core_bridge + 10 points. 75 %
2. `val` chain accuracy, core_net ≥ 65. 40 %
3. `val` retrieve accuracy within 1 point of core_bridge. 80 %
4. Comparisons: the same predictions, to the question (the net skips them). 95 %
5. `val` abstention F1 not more than 2 points under core_bridge. 55 %
   The risk: a chain no source answers gets an answer read again about the
   bridge, when the Evaluate core says enough.
6. `test` chain accuracy, core_net ≥ core_bridge + 10 points. 70 %
7. Warnings on answerable one-hop questions: under 3 % of them. 75 %
