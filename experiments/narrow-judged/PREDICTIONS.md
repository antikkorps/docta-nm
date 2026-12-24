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

### Reading of the check (2026-12-23)

`val`, seed 1, core_net; the runs with Confront are the tour's and the
first arm's loop above.

| | tour core, Confront | tour core, none | arm core, Confront | arm core, none |
|---|---|---|---|---|
| chains right | 77.4 | 80.7 | 59.4 | 80.1 |
| unanswerable two-hop answered (of 2,125) | 356 | 355 | 124 | 12 |
| retrieve right | 85.3 | 79.8 | 84.2 | 79.2 |
| traps right (1,003) | 80.4 | 36.0 | 78.2 | 35.8 |
| overall | 81.0 | 80.2 | 75.3 | 80.3 |
| abstention F1 | 83.4 | 82.2 | 83.3 | 84.4 |

core_bridge, arm core, no Confront: 34 unanswerable two-hop answered, chains
45.7 (tour core: 109 and 50.0).

1. Missed: the tour's core gains 3.3 points of chains without Confront, so
   Confront already cost the tour's loop chains.
2. Holds (80.1).
3. Missed: the arm's core is 0.6 point under the tour's core, not more than
   2. The abstentions are not another cause on this seed: without Confront
   the arm's core loses nothing on chains and answers 12 unanswerable
   two-hop questions where the tour's core answers 355.
4. Holds (12 against 34).

So on seed 1 the whole loss of the first arm in the loop is Confront's
per-source judgment of two-hop questions, and the first arm does what it
was built for once Confront leaves chains alone. Confront itself cannot go:
it carries the traps (80 against 36) and 5 points of retrieve. All traps
are one-hop questions.

Upper bound, composed offline from these predictions with ground truth
choosing the run (`bound.py`: two-hop questions from the run without
Confront, the rest from the run with it; a bound, not a loop): arm core, chains 80.1, traps
78.2, retrieve 84.2, overall 82.0, F1 85.7; tour core, 80.7, 80.4, 85.3,
82.0, 83.7.

## Check: Confront leaves a chain to the net

Written before it runs. The loop has to tell a chain without ground truth
and without a seen wording. Two signals were calibrated on the first
readings of the tour's traces (`chain_signal.py`, 300 questions per kind, seed 1,
`val`), before any long run:

| fires on | a bridge is pointed at | the net's test |
|---|---|---|
| answerable chains | 282 | 277 |
| unanswerable two-hop | 201 | 193 |
| one-hop answerable | 164 | 6 |
| one-hop unanswerable | 163 | 134 |
| traps (841) | 408 | 2 |

The first signal would take Confront away from half the traps: dropped. The
net's test is the one core_net already applies before it checks an answer:
the answer read is not said of the subject, and a bridge is pointed at.
With it, the per-source disputes left on 600 two-hop first readings are 0
for the tour's core (21 before) and 24 for the first arm's core (112
before).

Change (branch `confront-chains`, from dev): for core_net with
`--confront read`, a question the net's test marks as a chain is not judged
source by source; the rest of Confront is untouched, core_bridge too.

Known limits, found by the independent review of the change and left in on
purpose, for the runs to measure: a one-hop trap is no longer confronted when
the Read core, on everything read, lands on a neighbour's sentence while a
bridge is pointed at, or when its answer is a name said by a pronoun
sentence. On the first readings above that is 2 traps of 841 and 6 one-hop
answerable questions of 300; the traps and retrieve scores are in the rule
for that reason.

Runs: `val`, the tour's Read cores; the tour's Evaluate core seed 1, the
first arm's Evaluate core seeds 1 and 2 (seed 2 is the arm's worst: both
halves of its rule failed).

Rule for going further (a candidate to discuss, not a recipe yet): with the
first arm's core, on both seeds, core_net answers no more unanswerable
two-hop questions than core_bridge and its chain accuracy is not more than
2 points under the tour's (77.4, 75.1); traps and retrieve are not more than
1 point under the same core with the whole Confront.

Predictions (odds):

1. Tour's core, seed 1: chains at 79 or more. 80 %
2. First arm's core, seed 1: chains at 78 or more. 75 %
3. First arm's core, seed 1: core_net answers at most 80 unanswerable
   two-hop questions (12 without Confront, 124 with it). 65 %
4. Traps within 1 point of the same core with the whole Confront, both
   cores, seed 1. 85 %
5. First arm's core, seed 1: overall at 81.0 or more. 65 %
6. First arm's core, seed 2: chains at 70 or more (36.4 with the whole
   Confront). 55 %
7. First arm's core, seed 2: core_net answers no more unanswerable two-hop
   questions than core_bridge. 60 %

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

### Reading of the second arm, first part, seed 1 (2026-12-23)

Trained at commit 839f85d of `narrow-judged`, 223,208 train examples, ended
02:07. Tour's core, first arm's, second arm's.

| seed 1 | tour | first arm | second arm |
|---|---|---|---|
| D, single source, not enough, accepted of 2000 | 273 | 304 | 73 |
| D, single source, enough, accepted of 150 | 141 | 139 | 146 |
| E, joined, not enough, accepted of 2000 | 875 | 881 | 721 |
| E, joined, enough, accepted of 2000 | 1880 | 1902 | 1898 |
| A, no source answers, accepted of 400 | 130 | 6 | 11 |
| A, answerable, accepted of 400 | 314 | 340 | 373 |
| B, label not enough, accepted of 2000 | 714 | 13 | 50 |
| B, label enough, accepted of 2000 | 1693 | 1927 | 1986 |
| C | 86.4 | 88.8 | 88.2 |

On seed 1 the first part of the rule holds (D 73 and 146, A 11, C 88.2);
seed 2 trains. The loop of seed 1 was started without waiting for it.

Prediction 3 is missed on seed 1: 721, not under 300. Split by the hop the
joined text holds (`joined_split.py`, 1,500 of the "not enough"):

| accepted | tour | first arm | second arm |
|---|---|---|---|
| the fact's source with another (749) | 26 | 121 | 19 |
| the link's source with another (751) | 639 | 549 | 529 |

The joined examples took back what the first arm had lost on the fact's
side and taught next to nothing on the link's side: with the link and a
value of the asked kind said of someone else, every core says enough about
seven times in ten (nine in ten when a founding year is asked). The
Evaluate core does not tie the value to the bridge; in the loop that is the
net's work, which checks it in code.

### Reading of the second arm in the loop, seed 1 (2026-12-23)

`val`, code ce5feaf, the whole Confront, the tour's Read core; run on the
Ryzen, ended 04:05. Tour, then second arm.

| seed 1 | tour | second arm |
|---|---|---|
| core_net, chains right | 77.4 | 87.6 |
| core_net, unanswerable two-hop answered (of 2,125) | 356 | 41 |
| core_bridge, the same | 139 | 58 |
| core_net, overall | 81.0 | 84.8 |
| core_net, abstention F1 | 83.4 | 88.0 |
| core_net, comparisons right | 80.0 | 84.9 |
| core_net, retrieve right | 85.3 | 81.9 |
| core_net, traps right (1,003) | 80.4 | 73.9 |
| core_net, traps, fooled | 14.9 | 23.4 |
| core_net, citation precision, recall | 93.3, 81.0 | 96.3, 85.5 |

The rule holds on seed 1: core_net answers fewer unanswerable two-hop
questions than core_bridge (41 against 58) and its chains are 10.2 points
over the tour's. Predictions 6, 7 and 8 hold; 7 was given 15 %, and the
reason given for it was wrong: the recall on whole readings came back with
this arm (chains that dig and never get an enough: 103 for the tour, 464
for the first arm, 173 here).

**What the rule did not look at, and should have.** Traps lose 6.5 points
and retrieve 3.4: the core is fooled by a false claim on 23.4 % of the
traps against 14.9 %, and exits as undecidable on 71 % of the undecidable
ones against 89 %. Confront only weighs the sources the Evaluate core
judges enough alone; on the first readings (`chain_signal.py`, 300 per
kind) this core sees a dispute on 591 of 841 traps where the tour's core
sees 693, and on 38 of 300 one-hop answerable questions where it sees 14.
On two-hop questions it sees 2 disputes of 600 where the tour's core sees
21 and the first arm's 112: what the arm was built for. So the single
sources of two-hop questions were taught, and the judgment of a single
source of a one-hop question moved with them; no example of the arm holds
that case.

Each source of a one-hop first reading judged alone (`one_hop_sources.py`,
300 questions per kind, seed 1), enough alone for the tour's core, the
first arm's and the second arm's:

| the source holds | tour | first arm | second arm |
|---|---|---|---|
| plain one-hop: the asked fact (297) | 291 | 273 | 273 |
| plain one-hop: neither (1,200) | 17 | 20 | 50 |
| contradiction: the asked fact (293) | 281 | 270 | 263 |
| contradiction: a false claim on it (289) | 282 | 281 | 231 |
| false consensus: the asked fact (228) | 223 | 214 | 204 |
| false consensus: a false claim on it (938) | 932 | 932 | 813 |

The second arm's core lets go of the sources that state a false claim: one
in six is no longer enough alone, so Confront never weighs it against the
truth. No example of any arm teaches that case: an ordinary reading is
labelled by the sources the answer requires, and a false claim is none of
them. The tour's core judged it right without having been taught to. What
Confront asks the Evaluate core (does this source state the asked fact,
true or not?) is not what its label says (is the answer supported?); that
is a design question for the next step, not settled here.

### Reading of the check where Confront leaves a chain to the net, seed 1 (2026-12-23)

`val`, branch `confront-chains` (10d11c3), the tour's Read core; run on the
Ryzen, ended 04:25. core_net; the whole Confront, then chains left to the net.

| seed 1 | tour's core | first arm's core |
|---|---|---|
| chains right | 77.4 → 80.7 | 59.4 → 80.1 |
| unanswerable two-hop answered (of 2,125) | 356 → 355 | 124 → 19 |
| retrieve right | 85.3 → 85.2 | 84.2 → 84.1 |
| traps right | 80.4 → 80.3 | 78.2 → 78.1 |
| overall | 81.0 → 82.0 | 75.3 → 82.0 |
| abstention F1 | 83.4 → 83.7 | 83.3 → 85.8 |

core_bridge is unchanged, as it must be (144 unanswerable two-hop answered
with the first arm's core, 139 with the tour's).

1. Holds: 80.7.
2. Holds: 80.1.
3. Holds: 19.
4. Holds: 0.1 point under, both cores (one trap question each).
5. Holds: 82.0.

Both runs reach the bound composed with ground truth (80.7 and 80.1 on
chains, 82.0 overall): the net's test finds the chains well enough for
Confront. On seed 1 the candidate rule holds for the first arm's core:
19 against 144, chains 2.7 points over the tour's, traps and retrieve 0.1
under. Seed 2 runs.

### One more cell: the second arm's core, chains left to the net

Written before it runs. `val`, seed 1, branch `confront-chains`, the second
arm's Evaluate core. That core already sees 2 disputes on 600 two-hop first
readings, so the change should move little; its traps do not depend on it.

1. Chains within 1 point of 87.6. 70 %
2. core_net answers at most 41 unanswerable two-hop questions. 60 %
3. Traps within 0.3 point of 73.9. 90 %

### Reading of the second arm, first part, seed 2 (2026-12-23)

Training ended 05:00. Tour's core, first arm's, second arm's.

| seed 2 | tour | first arm | second arm |
|---|---|---|---|
| D, single source, not enough, accepted of 2000 | 154 | 579 | 74 |
| D, single source, enough, accepted of 150 | 132 | 150 | 139 |
| E, joined, not enough, accepted of 2000 | 700 | 1378 | 667 |
| E, joined, enough, accepted of 2000 | 1680 | 1989 | 1809 |
| A, no source answers, accepted of 400 | 73 | 11 | 8 |
| A, answerable, accepted of 400 | 262 | 393 | 389 |
| B, label not enough, accepted of 2000 | 235 | 33 | 40 |
| B, label enough, accepted of 2000 | 1278 | 1996 | 1946 |
| C | 85.9 | 87.3 | 87.7 |

**The first part of the rule holds on both seeds.** Predictions 1, 2, 4 and
5 hold; 3 is missed on both seeds (721 and 667, not under 300).

The single sources of one-hop questions on seed 2 (`one_hop_sources.py`,
tour's core then second arm's): a false claim enough alone on 261 then 271
of 289 contradictions and 906 then 903 of 938 false consensus; the asked
fact on 259 then 269 of 293 and 206 then 210 of 228. The loss seen on seed
1 is not there on seed 2: untaught, that judgment moves with the seed.

**Seed 3 added**, written before it trains: two seeds that disagree do not
say whether the second arm costs traps. Same data, same fit, seed 3, then
the same measures and the loop on `val`. No rule hangs on it. Prediction:
a false claim is enough alone at least as often as for the tour's core of
seed 3, within 3 %, on both kinds of trap. 50 %

### Reading of the check where Confront leaves a chain to the net, seed 2 (2026-12-23)

`val`, first arm's core, branch `confront-chains`; ended 05:55. core_net.

| seed 2 | tour, whole Confront | first arm, whole Confront | first arm, chains left |
|---|---|---|---|
| chains right | 75.1 | 36.4 | 84.5 |
| unanswerable two-hop answered (of 2,125) | 137 | 306 | 52 |
| retrieve right | 79.5 | 73.7 | 73.7 |
| traps right | 73.9 | 64.3 | 64.3 |
| overall | 79.0 | 65.0 | 80.8 |
| abstention F1 | 82.6 | 78.8 | 85.3 |

core_bridge, same run: 304 unanswerable two-hop answered.

6. Holds: 84.5.
7. Holds: 52 against 304.

**The candidate rule holds on both seeds**: with the first arm's core,
core_net answers fewer unanswerable two-hop questions than core_bridge (19
against 144, 52 against 304), its chains are over the tour's (80.1 against
77.4, 84.5 against 75.1), and traps and retrieve are within 0.1 point of the
same core with the whole Confront.

What that rule compares to is the same core, so it does not show this: on
seed 2 the first arm's core itself, whatever Confront does with chains, has
traps 9.6 points and retrieve 5.8 points under the tour's. It is the same
thing as for the second arm's seed 1: how a single source of a one-hop
question is judged is taught by no example and moves with the seed and the
arm. The code change treats the chains; it does not treat that.

### Reading of the second arm in the loop, seed 2, and of the extra cell (2026-12-23)

`val`, code ce5feaf, the whole Confront; ended 06:39. core_net.

| seed 2 | tour | second arm |
|---|---|---|
| chains right | 75.1 | 83.7 |
| unanswerable two-hop answered (of 2,125) | 137 | 36 |
| core_bridge, the same | 55 | 53 |
| retrieve right | 79.5 | 81.9 |
| comparisons right | 82.3 | 84.4 |
| traps right | 73.9 | 75.9 |
| traps, fooled | 18.2 | 17.0 |
| overall | 79.0 | 83.3 |
| abstention F1 | 82.6 | 86.7 |

**The second arm's rule holds on both seeds**: core_net answers fewer
unanswerable two-hop questions than core_bridge (41 against 58, 36 against
53) and its chains are 10.2 and 8.6 points over the tour's. On seed 2 traps
and retrieve are over the tour's, as the single sources of that seed said
they would be; the loss on traps is seed 1's.

The extra cell (second arm's core, seed 1, chains left to the net): chains
88.1 (87.6 with the whole Confront), 36 unanswerable two-hop answered (41),
traps 73.8 (73.9). Its three predictions hold; the change moves little for
a core that no longer sees disputes in chains.

**Correction** to the reading of seed 1 above. "No example of any arm
teaches that case" was wrong as written: on a trap question a whole reading
is labelled enough once any source stating its fact was read, true or
false (`trap_claims`). What no example holds is one source of a one-hop
question alone, which is what Confront hands the core. The label Confront
needs is therefore the one the readings of traps already carry.

## Third arm: single sources of one-hop questions judged too

Written before it trains. Decided with Franck on 2026-12-23: the change of
Confront is kept whatever the core (pull request after the whole test
suite), and a third arm is trained; traps and retrieve enter the rule.
Seed 3 of the second arm, started at 05:25, was stopped at 06:36 for it,
its output deleted; its prediction is void.

**Data.** The second arm's, plus one kind of example from the same train
readings (`docta_train.stated_examples`, commit 302388b of `narrow-judged`):
each source read for a one-hop question that compares nothing, alone;
enough when it states the asked fact, true or false (for an undecidable
trap, the contested fact of its subject). A "not enough" is kept whole
when it names the subject and states the asked kind of fact of another,
the one case that asks to tie the fact to the subject; one in three is
kept when it holds one of the two; none when it holds neither. 40,072
enough and 46,954 not enough are built; balanced as a round of its own,
69,120 are drawn (of the "not enough" drawn, 14 % hold both cues, 54 % the
subject only, 32 % the kind of fact only), and the 223,208 examples the
second arm drew are drawn unchanged (checked, seeds 1 and 2). 292,328
examples in all. Same fit as the tour, seeds 1 and 2.

An independent review of the first version (commit 098fb0c) recomputed
every label: 4 were wrong (an undecidable trap whose contested fact cannot
be told, two questions of one world; they give no example now) and it
found the "not enough" holding both cues to be 8 % of the draw, which is
why the others are thinned. Corrected before training.

**Measures.** A to E as before, and two more. References: tour's core then
second arm's.

| | seed 1 | seed 2 |
|---|---|---|
| F, a false claim enough alone, contradiction, of 289 | 282, 231 | 261, 271 |
| F, a false claim enough alone, false consensus, of 938 | 932, 813 | 906, 903 |
| F, the asked fact enough alone, plain one-hop, of 297 | 291, 273 | 270, 278 |
| F, neither, enough alone, plain one-hop, of 1,200 | 17, 50 | 42, 37 |
| G, built validation examples, enough, accepted of 2000 | 1939, 1806 | 1826, 1883 |
| G, built validation examples, not enough, accepted of 2000 | 28, 69 | 68, 59 |
| H, not enough holding both cues, accepted of 966 | 42, 42 | 38, 32 |

F is `one_hop_sources.py` on the tour's first readings of the seed; G is
`judge.py` on the validation examples built the same way; H is
`stated_split.py` on the same. H says the cores already tie a one-hop fact
to its subject (4 % accepted), unlike the two joined sources of measure E.

**Rule.** The arm goes on to the loop if, on both seeds: D as for the
second arm (not enough 100 at most, enough 120 at least); A, no source
answers, 20 of 400 at most; C not more than 1 point under the tour's
reference; F, a false claim enough alone on 270 of 289 and 900 of 938 at
least. In the loop (`val`, the tour's Read cores, the whole Confront at
ce5feaf so that it compares to the two other arms), on both seeds: core_net
answers no more unanswerable two-hop questions than core_bridge; its chain
accuracy is not more than 2 points under the tour's (77.4, 75.1); its
traps and its retrieve are not more than 1 point under the tour's (80.4 and
85.3, 73.9 and 79.5).

**Predictions (odds)**

1. F, false claims: 270 and 900 at least on both seeds. 70 %
2. F, the asked fact of a plain one-hop question: 280 of 297 at least on
   both seeds. 65 %
3. G: enough 1,900 at least and not enough 60 at most, both seeds. 65 %
4. D, A and C hold as for the second arm, both seeds. 70 %
5. Loop, chains at 82 or more on both seeds. 60 %
6. Loop, traps not more than 1 point under the tour's on both seeds. 55 %
7. Loop, retrieve not more than 1 point under the tour's on both seeds
   (seed 1 asks for 84.3; the second arm has 81.9). 40 %
8. Loop, core_net answers no more unanswerable two-hop questions than
   core_bridge on both seeds. 70 %

Launch note: the third arm's fit started 2026-12-23 07:16 on the Mac, seed 1
then seed 2, after this protocol was pushed (dc5a022).

### The change of Confront on the tour's five seeds

Written after the runs were started (06:57, on the Ryzen) and before any
of them ended: the change goes to a pull request, and a claim there needs
more than one seed. `val`, branch `confront-chains` (10d11c3), the tour's
Evaluate and Read cores, seeds 2 to 5; seed 1 is read above. Compared with
the tour's own loop, seed by seed, core_net.

1. Chains over the tour's on five seeds of five. 75 %
2. Median chain accuracy at 79 or more (77.4 for the tour). 65 %
3. Traps and retrieve within 0.3 point of the tour's on every seed. 85 %
4. Overall over the tour's on five seeds of five. 75 %

#### Reading (2026-12-23)

Seeds 2 to 5 ended 09:30. core_net, `val`, the tour's cores; the tour's own
loop, then the same with chains left to the net; seeds 1 to 5, median first.

| | tour | chains left to the net | by seed |
|---|---|---|---|
| chains right | 77.4 | 77.9 | +3.3, +0.6, +0.2, +3.8, +2.9 |
| overall | 81.0 | 82.0 | +1.1, +0.2, +0.1, +1.2, +0.9 |
| abstention F1 | 84.8 | 85.2 | +0.3, +0.1, 0.0, +0.4, +0.3 |
| retrieve right | 85.1 | 85.1 | 0.0 on four seeds, -0.1 on one |
| traps right | 79.7 | 79.7 | 0.0 on three seeds, -0.1 on two |
| comparisons right | 82.5 | 82.5 | unchanged |
| unanswerable two-hop answered (of 2,125) | 204 | 204 | -1, -3, 0, -19, -11 |

1. Holds: chains over the tour's on five seeds of five.
2. Missed: the median is 77.9, not 79. The gain is 3 points or more on
   three seeds and under 1 on two (seeds 2 and 3), where Confront disputed
   few chains to begin with; a median of gains is not the gain of medians.
3. Holds: traps and retrieve within 0.1 point on every seed.
4. Holds: overall over the tour's on five seeds of five.

The change costs nothing measured and gains chains on every seed, with any
of the three Evaluate cores tried. It does not treat the unanswerable
two-hop questions answered: that is the arms' work.

### Reading of the third arm, first part, seed 1 (2026-12-23)

Trained at commit 302388b of `narrow-judged`, 292,328 train examples, ended
10:57. Tour's core, second arm's, third arm's.

| seed 1 | tour | second arm | third arm | rule |
|---|---|---|---|---|
| F, false claim enough alone, contradiction, of 289 | 282 | 231 | 279 | 270 at least |
| F, false claim enough alone, false consensus, of 938 | 932 | 813 | 927 | 900 at least |
| F, asked fact enough alone, plain one-hop, of 297 | 291 | 273 | 292 | |
| F, neither, enough alone, plain one-hop, of 1,200 | 17 | 50 | 4 | |
| G, built examples, enough, accepted of 2000 | 1939 | 1806 | 1944 | |
| G, built examples, not enough, accepted of 2000 | 28 | 69 | 13 | |
| H, not enough holding both cues, accepted of 966 | 42 | 42 | 31 | |
| D, single source of a chain, not enough, accepted of 2000 | 273 | 73 | 59 | 100 at most |
| D, single source of a chain, enough, accepted of 150 | 141 | 146 | 143 | 120 at least |
| E, joined, not enough, accepted of 2000 | 875 | 721 | 623 | |
| A, no source answers, accepted of 400 | 130 | 11 | 6 | 20 at most |
| A, answerable, accepted of 400 | 314 | 373 | 356 | |
| B, label not enough, accepted of 2000 | 714 | 50 | 25 | |
| B, label enough, accepted of 2000 | 1693 | 1986 | 1931 | |
| C | 86.4 | 88.2 | 88.7 | 85.4 at least |

On seed 1 the first part of the rule holds, and the judgment of a single
source of a one-hop question is back at the tour's level or better on every
line of F. Predictions 1 to 4 hold on this seed. The loop of seed 1 started
at 10:59; seed 2 trains.

### Reading of the third arm in the loop, seed 1 (2026-12-23)

`val`, code ce5feaf, the whole Confront, the tour's Read core. The run
started at 10:59 was cut at 11:07 when the database's container restarted
(a system package installed on that machine); started again at 11:08 from
nothing, ended 12:02. core_net.

| seed 1 | tour | second arm | third arm | rule |
|---|---|---|---|---|
| chains right | 77.4 | 87.6 | 82.2 | 75.4 at least |
| unanswerable two-hop answered (of 2,125) | 356 | 41 | 20 | |
| core_bridge, the same | 139 | 58 | 42 | core_net no more |
| traps right | 80.4 | 73.9 | 79.9 | 79.4 at least |
| traps, fooled | 14.9 | 23.4 | 13.7 | |
| undecidable traps exited | 88.8 | 71.4 | 88.8 | |
| retrieve right | 85.3 | 81.9 | 86.4 | 84.3 at least |
| comparisons right | 80.0 | 84.9 | 84.3 | |
| overall | 81.0 | 84.8 | 84.3 | |
| abstention F1 | 83.4 | 88.0 | 87.0 | |
| citation precision, recall | 93.3, 81.0 | 96.3, 85.5 | 98.1, 83.9 | |

**The rule holds on seed 1**, traps and retrieve included. Predictions 5 to
8 hold on this seed (7, retrieve, was given 40 %).

Against the second arm: traps come back to the tour's level (the core is
fooled less often than the tour's), retrieve is over the tour's, and
chains are 5.4 points under the second arm's, still 4.8 over the tour's.
The chains lost are answerable ones that dig and never get an "enough"
(425, for 173 with the second arm and 103 with the tour): this core says
enough less often on a whole reading, which is also why it answers 20
unanswerable two-hop questions where the second arm's answers 41.

### One more cell: the third arm's core with the loop of `dev`

Written before it runs. The change of Confront is merged (c54885e); the
loop that would go on five seeds is `dev`'s, not ce5feaf's. `val`, seed 1,
the third arm's Evaluate core, the tour's Read core, code c54885e.

1. Chains at 82.2 or more (the whole Confront's figure). 75 %
2. Chains at 84 or more. 35 %: this core sees few disputes in chains, as
   the second arm's did, so little is left for the change to give back.
3. Traps and retrieve within 0.2 point of 79.9 and 86.4. 85 %
4. core_net answers at most 20 unanswerable two-hop questions. 65 %

#### Reading (2026-12-23)

Ended 13:25. core_net, seed 1, the third arm's core; the whole Confront
(ce5feaf), then `dev`'s loop (c54885e).

| | whole Confront | `dev`'s loop |
|---|---|---|
| chains right | 82.2 | 82.2 |
| unanswerable two-hop answered (of 2,125) | 20 | 19 |
| traps right | 79.9 | 79.8 |
| retrieve right | 86.4 | 86.4 |
| overall | 84.3 | 84.3 |

1. Holds, barely: the chains do not move.
2. Missed, as expected: nothing is given back, since this core sees almost
   no dispute in a chain to begin with.
3. Holds: one trap question less, retrieve unchanged.
4. Holds: 19.

With a core taught to judge a single source, the change of Confront is a
safety net that no longer has anything to catch; it stays for the cores
that were not, and costs nothing here.

### Reading of the third arm, first part, seed 2 (2026-12-23)

Training ended 14:41. Tour's core, second arm's, third arm's.

| seed 2 | tour | second arm | third arm | rule |
|---|---|---|---|---|
| F, false claim enough alone, contradiction, of 289 | 261 | 271 | 287 | 270 at least |
| F, false claim enough alone, false consensus, of 938 | 906 | 903 | 930 | 900 at least |
| F, asked fact enough alone, plain one-hop, of 297 | 270 | 278 | 291 | |
| F, neither, enough alone, plain one-hop, of 1,200 | 42 | 37 | 1 | |
| G, built examples, enough, accepted of 2000 | 1826 | 1883 | 1959 | |
| G, built examples, not enough, accepted of 2000 | 68 | 59 | 6 | |
| H, not enough holding both cues, accepted of 966 | 38 | 32 | 16 | |
| D, single source of a chain, not enough, accepted of 2000 | 154 | 74 | 60 | 100 at most |
| D, single source of a chain, enough, accepted of 150 | 132 | 139 | 140 | 120 at least |
| E, joined, not enough, accepted of 2000 | 700 | 667 | 681 | |
| A, no source answers, accepted of 400 | 73 | 8 | 7 | 20 at most |
| A, answerable, accepted of 400 | 262 | 389 | 392 | |
| B, label not enough, accepted of 2000 | 235 | 40 | 31 | |
| B, label enough, accepted of 2000 | 1278 | 1946 | 1979 | |
| C | 85.9 | 87.7 | 87.4 | 84.9 at least |

**The first part of the rule holds on both seeds.** Predictions 1 to 4 hold
on both. On this seed the tour's own core was the weak one on single
sources of one-hop questions (261 of 289 false claims); the third arm's is
over it on every line of F, as on seed 1: the judgment no longer moves
with the seed. The loop of seed 2 started at 14:42.

### Reading of the third arm in the loop, seed 2 (2026-12-23)

`val`, code ce5feaf, the whole Confront; ended 15:36. core_net.

| seed 2 | tour | second arm | third arm | rule |
|---|---|---|---|---|
| chains right | 75.1 | 83.7 | 86.1 | 73.1 at least |
| unanswerable two-hop answered (of 2,125) | 137 | 36 | 24 | |
| core_bridge, the same | 55 | 53 | 48 | core_net no more |
| traps right | 73.9 | 75.9 | 80.8 | 72.9 at least |
| traps, fooled | 18.2 | 17.0 | 14.0 | |
| retrieve right | 79.5 | 81.9 | 87.1 | 78.5 at least |
| comparisons right | 82.3 | 84.4 | 75.6 | |
| overall | 79.0 | 83.3 | 82.9 | |
| abstention F1 | 82.6 | 86.7 | 85.9 | |
| citation precision, recall | 94.9, 79.1 | 96.8, 83.7 | 98.0, 82.2 | |

**The rule holds on both seeds**: core_net answers fewer unanswerable
two-hop questions than core_bridge (20 against 42, 24 against 48), chains
are 4.8 and 11.0 points over the tour's, traps within 0.5 point on seed 1
and 6.9 over on seed 2, retrieve 1.1 and 7.6 over. Predictions 5 to 8 hold
on both seeds.

**Not in the rule, and it moved: comparisons, on seed 2.** 6.7 points under
the tour's, where seed 1 is 4.3 over. The loop abstains on 23.8 % of the
comparisons it could answer (16.9 % for the tour, 15.2 % on seed 1). The
cause is in the core: on 400 whole readings of comparisons labelled enough
(the tour's `val` examples), this core says enough 362 times, where the
tour's core of seed 2 says it 391 times, the second arm's 398 and this
arm's seed 1 396. No example of the third arm is a comparison: as with
single sources before it, a judgment the arm does not teach moved with the
seed. Two seeds do not say whether it is this seed's or the arm's.

## Third arm on five seeds

Written before seeds 3 to 5 train. The arm holds its rule on two seeds; a
recipe needs five, and the comparisons of seed 2 need three more to be
read.

**What runs.** The third arm's fit, seeds 3, 4 and 5, on the same data
(`stated-1/data/pairs`, 292,328 examples drawn), at commit 302388b of
`narrow-judged`. Then the loop with each seed's own Read core of the tour
and `dev`'s code (c54885e, the change of Confront in), on `val` for the five
seeds and on `test` for the five seeds. Seeds 1 and 2 are run again on
`val` with that code, so that the five are read on the same loop; their
figures above, with the whole Confront, stay as they are.

The Read cores, the worlds and every other example are the tour's: only
the Evaluate core changes, so the tour's own five seeds are the reference,
seed by seed. `test` is read here for the first time for any arm, once.

**Rule.** The arm becomes the recipe (`[evaluate] judged = ["narrow",
"single", "stated"]`) if, on medians over five seeds, core_net:

- on `val` and on `test`, overall and abstention F1 are not under the
  tour's (81.0 and 84.8; 80.7 and 83.9);
- on `val` and on `test`, chains, retrieve, traps and comparisons are each
  not more than 1 point under the tour's (`val`: 77.4, 85.1, 79.7, 82.5);
- core_net answers no more unanswerable two-hop questions than core_bridge
  on at least four seeds of five, on `val` and on `test`.

**Predictions (odds)**

1. `val`, overall at 83 or more (median). 70 %
2. `val`, chains at 82 or more. 65 %
3. `val`, traps not more than 1 point under 79.7. 65 %
4. `val`, comparisons not more than 1 point under 82.5. 50 %: one seed of
   two is 6.7 under.
5. `val`, core_net answers fewer unanswerable two-hop questions than
   core_bridge on five seeds of five. 65 %
6. `test`, overall at 82 or more. 55 %
7. `test`, chains at 78 or more. 55 %
8. The whole rule holds. 40 %

If comparisons alone fail it, the next arm adds what this one lacks, whole
readings of comparisons being already in the data: the cause is looked for
in what the single-source examples changed for them before anything is
added.

### Reading of the third arm on five seeds (2026-12-24)

Seed 5's loop on `test` ended 04:38. core_net, the tour's Read cores, the
loop of `dev` (c54885e); the tour's own loop is the reference, as the rule
says. Medians over five seeds, then the arm's seeds 1 to 5
(`five_seeds.py`; run on the tour against itself it gives the rule's
reference figures back, and counts more unanswerable two-hop questions
answered by core_net than by core_bridge on every seed of the tour).

| `val` | tour | arm | arm by seed |
|---|---|---|---|
| overall | 81.0 | 84.8 | 84.3, 82.9, 84.8, 85.5, 85.6 |
| abstention F1 | 84.8 | 87.7 | 87.0, 85.9, 87.7, 87.9, 87.8 |
| chains right | 77.4 | 84.7 | 82.2, 86.1, 84.4, 84.7, 86.1 |
| retrieve right | 85.1 | 87.1 | 86.4, 87.1, 88.3, 89.0, 86.2 |
| comparisons right | 82.5 | 82.8 | 84.3, 75.6, 81.4, 82.8, 84.4 |
| traps right | 79.7 | 80.8 | 79.8, 80.8, 82.5, 82.2, 79.3 |
| unanswerable two-hop answered (of 2,125), core_net and core_bridge | | | 19 and 42, 24 and 48, 45 and 61, 21 and 35, 25 and 47 |

| `test` | tour | arm | arm by seed |
|---|---|---|---|
| overall | 80.7 | 83.7 | 82.9, 79.9, 84.1, 84.3, 83.7 |
| abstention F1 | 83.9 | 86.9 | 86.3, 86.2, 87.5, 86.9, 87.2 |
| chains right | 76.1 | 83.1 | 80.9, 76.1, 83.4, 83.1, 83.2 |
| retrieve right | 84.1 | 87.9 | 87.7, 86.5, 89.2, 89.0, 87.9 |
| comparisons right | 79.9 | 80.0 | 80.0, 76.9, 79.8, 80.7, 80.0 |
| traps right | 80.7 | 82.5 | 82.5, 82.5, 83.9, 83.5, 81.9 |
| unanswerable two-hop answered (of 1,931), core_net and core_bridge | | | 93 and 130, 95 and 134, 91 and 136, 85 and 123, 83 and 137 |

**The rule holds**, on each of its three lines, on `val` and on `test`.

1. Holds: `val` overall 84.8.
2. Holds: `val` chains 84.7.
3. Holds: `val` traps 80.8, over the tour's.
4. Holds: `val` comparisons 82.8, over the tour's.
5. Holds: fewer on five seeds of five.
6. Holds: `test` overall 83.7.
7. Holds: `test` chains 83.1.
8. Holds.

Eight of eight held with odds between 40 and 70 %: the odds were too low,
those on comparisons most of all, set on one seed of two.

What the figures do not settle:

- Seed 2's comparisons on `val` (75.6) stay alone of five; the tour's own
  seed 2 is at 82.3 there, so the drop belongs to this arm's seed 2. On
  `test` seed 2 is the lowest for the tour too (76.6, the arm 76.9): there
  it comes with the seed's other cores, not with the arm. One seed of five
  can still lose 7 points of comparisons on `val`; the cause is not found.
- Seed 2 is also the arm's lowest on `test` for chains (76.1, the others
  80.9 to 83.4) and overall (79.9).
- On `test` the unanswerable two-hop questions answered are 83 to 95 of
  1,931, four times `val`'s share. core_net stays under core_bridge on
  every seed, which is what the rule asks; the gap between the two splits
  is not explained here.

Next: the recipe change in its own pull request, then the second reading
of `ood` for the retained loop, its predictions written first.

## `ood`, second reading: the retained loop

Written before any of it runs. The rule holds, so the loop that comes out
of this protocol is the third arm's Evaluate cores, the tour's Read cores
and `dev`'s code (c54885e). `ood` is read once for it, five seeds, as
`experiments/forms-tour` announced; nothing was tuned on the first reading
and nothing will be on this one.

The reference is the tour's own reading of `ood` (code ce5feaf, core_net,
medians): chains 60.8, retrieve 82.2, overall 75.0, abstention F1 81.0,
traps 77.3, comparisons 80.2; unanswerable two-hop questions answered,
of 1,967: 462 for core_net (321 to 626), 249 for core_bridge. Two things
changed since, not one: the Evaluate cores, and Confront leaving a chain to
the net; this reading does not tell them apart.

Predictions (odds), core_net, medians over five seeds:

- O5. Overall above 75.0. 80 %
- O6. Chains at 65 or more. 55 %: the arm gained 7 points on `test`, but on
  `ood` a chain is lost first on a link wording or a combination no core
  saw, which the arm does not touch.
- O7. Abstention F1 at 81.0 or more. 75 %
- O8. Unanswerable two-hop questions answered: median under 231, half the
  tour's. 65 %
- O9. core_net answers no more of them than core_bridge on at least four
  seeds of five. 55 %
- O10. Retrieve at 82.2 or more. 70 %
- O11. Traps and comparisons each not more than 1 point under the tour's.
  65 %

Whatever it shows goes in the changelog line next to `test`.

### Reading of `ood` for the retained loop (2026-12-24)

Run once on the Ryzen, 05:07 to 08:16, after the predictions were pushed
(35def13); nothing was tuned on it. core_net, medians over five seeds, then
seeds 1 to 5. The tour's column is its own reading (`five_seeds.py` on the
tour against itself gives its published figures back).

| `ood` | tour | retained loop | by seed |
|---|---|---|---|
| overall | 75.0 | 81.0 | 80.0, 82.7, 69.4, 81.0, 81.6 |
| abstention F1 | 81.0 | 85.4 | 85.2, 87.4, 83.2, 85.4, 86.9 |
| chains right | 60.8 | 74.1 | 73.8, 79.4, 41.3, 74.1, 77.3 |
| retrieve right | 82.2 | 87.4 | 85.6, 88.0, 86.9, 87.7, 87.4 |
| comparisons right | 80.2 | 80.5 | 80.5, 80.7, 80.0, 81.2, 80.1 |
| traps right | 77.3 | 80.5 | 78.4, 80.8, 79.5, 80.5, 81.1 |
| unanswerable two-hop answered (of 1,967), core_net | 462 | 135 | 110, 135, 405, 107, 159 |
| the same, core_bridge | 249 | 142 | 116, 142, 391, 124, 162 |

- O5. Held: overall 81.0.
- O6. Held: chains 74.1.
- O7. Held: abstention F1 85.4.
- O8. Held: median 135.
- O9. Held, on four seeds of five; on seed 3 core_net answers 405 and
  core_bridge 391. Where it holds the margin is thin (6, 7, 17 and 3
  questions).
- O10. Held: retrieve 87.4.
- O11. Held: traps 80.5 and comparisons 80.5, both over the tour's.

Seven of seven; with the eight above, fifteen predictions in a row held at
odds of 40 to 80 %. The odds of this protocol are too low and should be
set higher for a change of the same kind.

What stays weak, said once:

- Seed 3 on `ood`: chains 41.3 where the four others have 73.8 to 79.4,
  and three times their unanswerable two-hop questions answered. It was
  the tour's weak seed too (36.6), and it is weak for the three models
  with either Evaluate core (core_read 14.4 both times, core_bridge 21.4
  and 21.3): it comes with that seed's Read core, which this arm does not
  retrain.
- The gain over the tour mixes the arm's Evaluate cores and Confront
  leaving a chain to the net; core_bridge moves too (249 to 142
  unanswerable two-hop questions answered), which only the first can
  explain.

### Diagnosis of seed 2's comparisons on `val` (2026-12-24)

Of the 386 comparisons seed 2 of the arm loses on `val` against the tour's
seed 2, all are abstentions (`not_found`), none a wrong answer, and 380
ask who was born earlier. In the traces the loop stops at the first
evaluation: the core says the excerpts are not enough, where seed 1 says
enough on the same excerpts.

Split by the wording of the sentences stating the births
(`wording_abstention.py`, needle "dates back"; with a needle no template
holds every question falls in "without"). Share of answerable questions
abstained on, `val`, core_net:

| sources say "the birth of {s} dates back to {o}" | comparisons (977) | retrieve (279) |
|---|---|---|
| tour, seeds 1 to 5 | 9.1, 5.2, 5.5, 8.1, 5.5 | 8.6, 10.0, 7.5, 9.7, 11.1 |
| arm, seeds 1 to 5 | 6.4, 44.1, 14.5, 12.8, 4.9 | 8.2, 8.2, 7.2, 7.9, 8.2 |

On every other comparison the arm's five seeds abstain on 17.6 to 17.9 %
(the tour 17.7 to 22.7).

- The wording is one of those held out of train for `val`: no sentence of
  train or `test` is written with it. That is why seed 2's comparisons are
  the tour's on `test`.
- Seed 2 reads the wording: on one-hop questions it abstains no more than
  the others. It refuses it only when two births are to be compared.
- Seeds 3 and 4 of the arm show the same in small (14.5 and 12.8 against
  5.5 and 8.1 for the tour): it comes with the arm, seed 2 has it worst.
- On `ood`, whose wordings no core saw, seed 2's comparisons are at 80.7,
  with the others. The fault is one wording in one use, not a general
  loss on unseen wordings.

Not found: why the arm's examples make a comparison on this wording
harder to judge enough. First thing to look at: what the single-source
examples say of one source of a comparison read alone. Also seen on the
way and not looked into: comparisons of elevation end as not found about
31 % of the time on `val`, every seed, tour and arm alike.
