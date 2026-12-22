# narrow-judged: the Evaluate core trained on what the net hands it

Written 2026-12-22, before any core of this arm is trained.

## Why

The forms tour's reading (`experiments/forms-tour`): core_net answers more
unanswerable two-hop questions than core_bridge on `val` (9.6 % against
4.5 %, medians). After a warning the Evaluate core judges only the
sentences naming the bridge and its link, and this tour's cores say enough
there when the bridge's other facts are all that is said. No training
example has that shape.

## The arm

`docta_train.narrow_examples` (branch `narrow-judged`, 2454940) builds, from each
Evaluate example of a chain whose link was read and tied by code, what the
loop would hand the core there (the net's own `views`), labelled enough only
when the link and the sentence stating the answer are both in it. On the
tour's data: 55,549 examples on `train` (37,292 enough, 18,257 not), 8,359
on `val`.

Corrected before any training, from the independent review of the code. A
link with nothing else read about the bridge is never judged by the loop
(it searches the bridge instead): 1,010 of the 3,638 "not enough" examples
on `val` were such, and one excerpt meant "not enough" 19 times in 20. They
are left out. And the label now asks that the link's own source still names
the subject and the answer's own source still holds the answer, once cut.
Known limit, kept for the reading: every example is cut around the true
bridge; a narrow view of a wrong name the core points at is never shown.

Balanced apart. Training balances labels within each question shape and
round. Narrow examples are a round of their own (found on a smoke run:
mixed into the first round they changed which ordinary examples were
drawn). Checked on the arm's data, seed 1: the 142,374 ordinary examples
drawn are the tour's, to the example, on seeds 1 and 2, and 27,588 narrow
ones are added, half of each label.

Training: the tour's Evaluate data (`runs/forms-1/data/pairs/train.jsonl`)
with the narrow `train` examples appended; `val` as the tour's, so the
logged accuracy is comparable. The tour's fit options to the letter, eight
epochs, epoch 8 kept, seeds 1 and 2. Nothing else changes. Reference: the
tour's Evaluate cores of the same seeds.

## Measures, with the reference cores (before the arm)

A. `forms-tour/narrow.py`: 400 warned two-hop questions of each kind from
the tour's own `val` traces of the seed; enough on the bridge and its link.

B. `judge.py` on the narrow `val` examples, 2,000 of each label.

C. The accuracy logged on the tour's `val` examples at epoch 8.

| reference | A: answerable | A: no source answers | B: label enough | B: label not enough | C |
|---|---|---|---|---|---|
| seed 1 | 314 | 130 | 1,693 | 714 | 86.4 |
| seed 2 | 262 | 73 | 1,278 | 235 | 85.9 |

(The what-names tour's core of seed 1, on B: 1,140 and 12.)

## Rule

The arm goes on to the loop if, on both seeds:

- A, no source answers: 20 of 400 at most;
- A, answerable: not under nine tenths of the reference (283 and 236);
- C: not more than 1 point under the reference.

Then, in the loop: `val`, the two seeds, the tour's Read cores and data,
`dev` at the commit the second judgment's rule keeps. The arm enters the
recipe (a five-seed Evaluate retrain, then the loop on `val` and `test`)
if, on both seeds, core_net answers no more unanswerable two-hop questions
than core_bridge in the same run, and its chain accuracy is not more than
2 points under the tour's for that seed (77.4 and 75.1).

If the first part fails, the arm is diagnosed (which narrow readings are
still accepted) before any other training.

## Predictions (odds)

1. A, no source answers ≤ 20 on both seeds. 65 %
2. A, answerable not under nine tenths of the reference on both seeds. 70 %
3. A, answerable above the reference on at least one seed (the core now
   knows the shape). 55 %
4. B, label not enough: under 150 of 2,000 on both seeds. 70 %
5. C within 1 point of the reference on both seeds. 80 %
6. The first part of the rule holds. 50 %
7. In the loop, if run: core_net answers no more unanswerable two-hop
   questions than core_bridge on both seeds. 60 %

## Reading of the first part (2026-12-22)

Arm trained at commit 2454940 of `narrow-judged`, 169,962 train examples.
Reference, then arm.

| | seed 1 | seed 2 |
|---|---|---|
| A, no source answers, accepted of 400 | 130 → 6 | 73 → 11 |
| A, answerable, accepted of 400 | 314 → 340 | 262 → 393 |
| B, label not enough, accepted | 714 → 13 | 235 → 33 |
| B, label enough, accepted | 1693 → 1927 | 1278 → 1996 |
| C | 86.4 → 88.8 | 85.9 → 87.3 |

The first part of the rule holds on both seeds. Predictions 1 to 6 held.

## Reading of the loop, seed 1 (2026-12-22)

`val`, code ce5feaf (the second judgment's rule failed: `dev` went back to
the tour's code), the tour's Read core, the arm's Evaluate core. Tour, then
arm, read with `forms-tour/blocks.py` and the scores.

| seed 1 | tour | arm |
|---|---|---|
| core_net, unanswerable two-hop answered, of 2125 | 356 | 124 |
| core_bridge, the same | 139 | 144 |
| core_net, chain accuracy | 77.4 | 59.4 |
| core_bridge, chain accuracy | 48.1 | 37.9 |
| core_net, overall, abstention F1 | 81.0, 83.4 | 75.3, 83.3 |

core_net answers fewer unanswerable two-hop questions than core_bridge
(124 against 144): that half holds on this seed, as prediction 7 says. Chain
accuracy is 18 points under the tour's, for 2 allowed: **the rule fails on
seed 1**, so it fails. Nothing more is trained. Seed 2 is still read, as the
protocol says, and for the diagnosis.

### Seed 2 (read after the diagnosis below was written)

| seed 2 | tour | arm |
|---|---|---|
| core_net, unanswerable two-hop answered, of 2125 | 137 | 306 |
| core_bridge, the same | 55 | 304 |
| core_net, chain accuracy | 75.1 | 36.4 |
| core_bridge, chain accuracy | 49.3 | 31.5 |
| core_net, overall, abstention F1 | 79.0, 82.6 | 65.0, 78.8 |

Both halves fail on seed 2 (306 against 304; 39 points under), and
prediction 7 with them. 1,046 chains the tour had right are answered wrong.
It fits the diagnosis: this seed's core is the one that judges single
sources enough most often (579 of 2,000 that are not, against 154 for the
tour's, measure D of the second arm).

## Diagnosis

The same 4,165 answerable chains, tour against arm (`transitions.py`, seed
1, core_net): 2,190 right in both; 575 right then abstained; 460 right then
wrong; 286 gained.

The wrong answers come from Confront, not from the net. The loop runs with
`--confront read`: unless `split_chain` knows the chain's wording, the
Evaluate core judges each source alone, and two sources judged enough with
two values make a dispute that Confront weighs. The answer is then the
weighed claim: the net is never asked, and the trace holds no warning where
the tour's held one on the same reading. On `val`, `split_chain` knows none
of 600 two-hop questions (its known limit). Replayed on what the tour's loop
read first (`disputed.py`, seed 1, 600 questions): the tour's core judges
248 single sources enough on 415 answerable chains and sees a dispute on 22
(5 %); the arm's core judges 394 enough and sees a dispute on 100 (24 %); on
185 unanswerable ones, 4 against 28. The arm's examples taught the core to
accept a short view that states a value; measure C never shows it a source
alone on a chain.

Not explained yet: 200 chains the tour's core judged enough at once and the
arm's core never does, though core_bridge's verdicts are more often enough
with the arm's core in every cell (one or two sources, second source read at
once or not).

## Check: the loop without Confront

Written before it runs. One run each, `val`, seed 1, code ce5feaf, the
tour's Read core, no `--confront`: the tour's Evaluate core, then the arm's.
A measure for the diagnosis, not a recipe: it says how much of the loss is
Confront's per-source judgment, so what a retrain must teach.

Predictions (odds):

1. Tour's core, core_net chain accuracy within 2 points of 77.4 (Confront
   weighs little there). 75 %
2. Arm's core, core_net chain accuracy at 68 or more (the 460 wrong answers
   come back, about 11 points). 60 %
3. Arm's core, core_net chain accuracy still more than 2 points under the
   tour's core in the same setting (the abstentions are another cause). 75 %
4. Arm's core, core_net answers no more unanswerable two-hop questions than
   core_bridge. 65 %

If 2 holds, the per-source view is the first thing a retrain must cover
(single sources of a chain, judged not enough). If 3 holds, the abstentions
are diagnosed next on these traces, where Confront no longer hides them.

## Second arm: single sources judged too

Written before it trains. The split of measure C by population (seed 1,
two-hop validation examples, 300 per cell) shows the first arm's core is
stricter everywhere, not only on the narrow view: readings labelled enough
are accepted 85 % of the time against 98 %, those labelled not enough 45 %
against 60 %. Two causes, then: Confront's single sources, and a lower
recall on whole readings. This arm treats the first, alone.

**Data.** The first arm's, plus two kinds of example from the same train
readings (`docta_train.single_examples`, commit 839f85d of `narrow-judged`):

- each source read that carries a hop of a two-hop question (one the
  chain stands on, or one about its bridge), alone: enough only when it is
  the one source stating both hops (133,840 not enough, 1,053 enough:
  balanced, 2,088 are drawn);
- since those are a handful, the same judgment at scale: for an answerable
  chain read with its two sources and another, the two joined as one source
  (enough), and each joined with another one (not enough), each in a drawn
  order (25,579 and 51,158; 51,158 are drawn, 54 and 56 words at the
  median). The other source is a hard one when one was read: beside the
  link, a source stating the asked kind of fact of someone else; beside the
  fact, a source naming the subject (the subject is named in 98 % of the
  drawn "not enough", 100 % of the "enough").

Each kind is balanced as a round of its own; the 169,962 examples the first
arm drew are drawn unchanged (checked). 223,208 examples in all. Same fit
as the tour, seeds 1 and 2.

**Measures**, on validation examples built the same way, 2,000 per label
at most. References: tour's core, then first arm's, seed 1 and seed 2.

| | seed 1 | seed 2 |
|---|---|---|
| D, single source, not enough, accepted of 2000 | 273, 304 | 154, 579 |
| D, single source, enough, accepted of 150 | 141, 139 | 132, 150 |
| E, joined, not enough, accepted of 2000 | 875, 881 | 700, 1378 |
| E, joined, enough, accepted of 2000 | 1880, 1902 | 1680, 1989 |

A, B and C as for the first arm.

**Rule.** The arm goes on to the loop if, on both seeds: D not enough is
accepted 100 times at most and D enough 120 times at least; A, no source
answers, 20 of 400 at most; C not more than 1 point under the tour's
reference. In the loop (`val`, code ce5feaf, the tour's Read cores), the
rule is the first arm's: core_net answers no more unanswerable two-hop
questions than core_bridge in the same run, and its chain accuracy is not
more than 2 points under the tour's (77.4 and 75.1).

**Predictions (odds)**

1. D, not enough: 100 at most on both seeds. 70 %
2. D, enough: 120 at least on both seeds. 65 %
3. E, not enough: under 300 on both seeds. 60 %
4. A, no source answers: 20 at most on both seeds. 65 %
5. C within 1 point of the tour's reference on both seeds. 75 %
6. In the loop, seed 1: core_net's chain accuracy at 68 or more (the wrong
   answers Confront made come back). 55 %
7. In the loop, seed 1: chain accuracy within 2 points of 77.4. 15 %: the
   recall on whole readings is not treated here.
8. In the loop, seed 1: core_net answers no more unanswerable two-hop
   questions than core_bridge. 60 %

An independent review of the first version of these examples (commit
b0fc159) found no wrong label and two weaknesses in what was drawn: single
sources about neither hop filled the draw, and the other source of a joined
"no" was seldom a hard one. Both were corrected before training (the fit
started on the first version was stopped after minutes and its output
deleted); the numbers above are the corrected data's.

If 6 holds and 7 fails, the next arm treats the recall on whole readings;
its cause is diagnosed first on the traces of the check without Confront.
