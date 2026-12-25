# negation-calibration: what a weight gives, with no model

Written 2026-12-25 16:15, before any of the measures below was run. Code: branch
`negation-scores` (on `schema-v6`), commit 83b4c8f or its reviewed
successor, named in the launch note. Design: `docs/design-negation.md`,
step 3.

## Why

The generator can deny (`--negation-weight`), the readers know a denial and
eval scores six cases apart. Before any core is trained on it, three things
must be known, none of which needs a model: what a weight puts in the
files, whether the files give the answer away without reading, and what the
rules we already have score. The arm's rule and predictions are written at
the end of this file, after these readings and before its launch.

## Part A: the files (no database)

`shares.py`: the recipe of `just gen` (`--seed 42 --worlds 1000`, split
0.7/0.1/0.1/0.1) at weights 0, 0.1, 0.25, 0.5 and 1, read from the JSONL
alone, per split.

1. **Counts**: sources that state a denial, questions per case and level.
2. **Tells**, each a rate a reader could use without reading the sources'
   sentences:
   - *asked polarity gives the label*: the share of answerable questions
     among those asking a denial, against the `plain` level;
   - *the other polarity gives the label*: among questions asking a denial,
     answerable when the plain fact is stated against when it is not; among
     plain questions with their denial stated, answerable against the
     `plain` level;
   - *"not" means no trap*: the share of trapped questions among one-hop
     questions on a link relation, with and without negation;
   - *a denial sits away from a lie*: the share of denials stated for facts
     under a false claim against the others.

**Rule.** A tell is acceptable when the two rates it compares are within 10
points of each other on train. A case is readable on a split when it holds
at least 100 questions there (a score read within about 10 points). A
weight is retained when every tell is acceptable; if a case is not readable
on val at the retained weight, the arm is not launched before either the
split or the generator gives it its 100.

**The measure moves.** At weight 0 every count of a case is 0 and
`by_polarity` is absent; on 400 worlds at 0.5 the six cases hold 58, 173,
104, 26, 26 and 17 questions (design note). The tells were measured once
by a reviewer on other seeds, before the pairing rule: asked polarity gave
the label then (a subject nothing was denied of was always unanswerable).

### Predictions (confidence after each)

1. At weight 0 nothing denies: 0 denying source, 0 question with a case, in
   every split. 99 %
2. Counts grow with the weight, and every denial of a weight is in the next
   one: at 1 the cases hold at least twice what they hold at 0.5. 60 %
3. *Asked polarity*: within 10 points at every weight. 75 %
4. *The other polarity*, the three comparisons: each within 10 points at
   0.5. 50 % (never measured; the pairing rule was written for the
   subject's other relation, not for this)
5. *"not" means no trap*: fails the rule. The trapped share among plain
   one-hop link questions is more than 10 points above that of questions
   asking a denial, which is 0. 85 %
6. *Away from a lie*: fails the rule (0.27 against 0.55 was read once). 80 %
7. Readable cases on val (100 worlds) at 0.5: at most two of six. 80 %
   On train (700 worlds) at 0.5: at least four of six. 70 %

Predictions 5 and 6 are known weaknesses of this step, written in the
design note: failing them does not stop the calibration, it sizes what the
false denial as a trap has to remove, and the arm's reading must say so.

## Part B: the rules we have (database, test and ood)

At the weight part A retains (0.5 if none is retained, to read the rules
anyway): `python -m docta_orchestrator.baseline` then `docta_eval`, in a
database of its own so the reference data stays loaded.

### Predictions

8. `always_abstain`: abstention recall 100 % in the three abstain cases,
   accuracy 0 in the three answer cases. 99 % (the check that the table is
   wired right)
9. `keyword` takes the name beside the subject whatever the polarity:
   - `denial_stated_alone`: accuracy at least 60 %. 60 %
   - `denial_asked_plain_only` and `plain_asked_denial_only`: abstention
     recall under 20 %. 75 %
   - `denial_beside_plain` and `plain_beside_denial`: accuracy between
     25 % and 75 %, two names to take one from. 60 %
10. `rule_evaluate` knows the seen plain wording only:
    - the three cases asking a denial: it abstains every time (accuracy 0,
      abstention recall 100 %). 90 %
    - `plain_asked_denial_only`: abstention recall at least 95 %. 85 %
    - `plain_beside_denial`: accuracy within 5 points of its `plain`
      level on test. 75 %
11. No model's scores on the `plain` and `other` levels differ by more
    than 2 points from the same recipe at weight 0. 60 % (a denial adds
    sentences and sources that a search can return)

## Part C: the floor that knows "not"

A rule reading the seen denying forms as `rule_evaluate` reads the plain
ones, written after parts A and B with its own tests. Its predictions are
added here before it is run.

## Results

### Part A, read 2026-12-25 17:03 (third run; the first reading, committed at 17:02 as ea4a87d, is in this file's history)

Data: `--seed 42 --worlds 1000`, the recipe of `just gen`, at each weight;
worldgen of `negation-scores` 83b4c8f; `shares.py` of this folder with
`docta_eval.polarity` of 2cdac8e.

**Two faults of the measure, both found by reading its output, both fixed
before any change to the generator.**

1. `shares.py` counted every `plain` question as answerable (it told
   answerable from the case's name, and `plain` holds both kinds). It now
   counts from the questions.
2. The `plain` level held 517 unanswerable comparisons on train: a
   comparison that misses one of its two facts names a single fact, like a
   question on one. With them `plain` read 50 % answerable against 64 % for
   a question asking a denial, and the first reading of this file called
   that a fault of the generator ("not" says "answerable"). It was the
   level. `docta_eval.polarity` now leaves them in `other` (2cdac8e, with
   its test); the six cases, the trap tell and the lie tell did not move by
   a count (checked).

The generator's own guard said so all along: on 600 worlds it holds the
unanswerable share of questions asking a denial within 5 points of that of
the one-hop questions. The measure was checked at weight 0 for zeros, not
for its level against that guard; the next measure of a rate is checked
against a number already known before it is read.

Questions per case on train (6363 questions) and val (801):

| weight | denial alone | denial beside plain | denial, plain only | denial, neither | plain beside denial | plain, denial only | plain | other |
|---|---|---|---|---|---|---|---|---|
| 0 train | 0 | 0 | 0 | 0 | 0 | 0 | 1811 | 4552 |
| 0.1 train | 0 | 4 | 3 | 0 | 26 | 9 | 1769 | 4552 |
| 0.25 train | 19 | 60 | 26 | 17 | 47 | 29 | 1613 | 4552 |
| 0.5 train | 106 | 338 | 205 | 47 | 48 | 35 | 1032 | 4552 |
| 0.5 val | 11 | 42 | 18 | 7 | 4 | 2 | 149 | 568 |
| 1 train | 299 | 869 | 498 | 144 | 0 | 0 | 1 | 4552 |
| 1 val | 40 | 109 | 66 | 18 | 0 | 0 | 0 | 568 |

Sources stating a denial (train): 0, 4.5 %, 10.7 %, 20.5 %, 36.5 %.

Tells on train:

| weight | answerable: plain | answerable: denial asked | denial asked, plain stated / not | plain asked, denial stated | trapped: plain / denial | denial stated: under a lie / others |
|---|---|---|---|---|---|---|
| 0 | 64.5 % |  |  /  |  | 22.7 % /  |  /  |
| 0.1 | 64.4 % | 57.1 % | 57.1 % /  | 74.3 % | 22.8 % / 0.0 % | 18.8 % / 52.0 % |
| 0.25 | 64.7 % | 64.8 % | 69.8 % / 52.8 % | 61.8 % | 23.7 % / 0.0 % | 19.4 % / 50.7 % |
| 0.5 | 65.6 % | 63.8 % | 62.2 % / 69.3 % | 57.8 % | 32.4 % / 0.0 % | 27.9 % / 50.4 % |
| 1 | 100.0 % | 64.5 % | 63.6 % / 67.5 % |  | 100.0 % / 0.0 % | 28.6 % / 50.1 % |

Predictions:

1. Holds: nothing denies at weight 0.
2. Fails in part. The four cases asking a denial more than double from 0.5
   to 1; the two plain cases fall to 0. That every denial of a weight is in
   the next one was not measured here.
3. Holds at 0.25 and 0.5 (64.7 against 64.8, 65.6 against 63.8). At 0.1
   the 7 questions asking a denial read 57 %: too few to say. At 1 one
   plain question is left: no level to compare with.
4. At 0.5 all three comparisons hold: 62.2 against 69.3 for the denial
   asked, 57.8 against 65.6 for the plain fact asked beside its denial (83
   questions). At 0.25 the first fails, 69.8 against 52.8, on 86 and 36
   questions.
5. Fails the rule as predicted: 32 % of the plain one-hop link questions
   are trapped at 0.5 (23 % at 0), none of those asking a denial.
6. Fails the rule as predicted: 28 % against 50 % at 0.5.
7. Holds for val: no case reaches 100 at 0.5 (the largest holds 42), one
   does at 1. Fails for train: three cases of six reach 100 at 0.5, not
   four.

**Reading by the rule.**

- Weight 1 is out: it leaves one plain one-hop question and no plain
  question beside a denial.
- 0.5 passes the two tells that are not known limits (3 and 4). 0.25 fails
  one comparison of tell 4 on small counts, and gives a quarter of 0.5's
  questions.
- Tells 5 and 6 fail at every weight, as written before the run: by the
  letter of the rule no weight is retained. They are the known limits of
  this step, and what the false denial as a trap has to remove.
- **No case is readable on val at any weight but 1**, and the two plain
  cases never are: 4 and 2 questions on val at 0.5. More worlds do not
  reach 100 (fifty times the corpus for the rarest). By the rule the arm
  is not launched until the generator gives the cases their 100: that is
  the next piece of work, before part B.

## Part A again: the cases made on purpose (written 2026-12-25 17:14, before the change exists)

Decided with Franck on 2026-12-25: the evaluation splits come from 4000
worlds instead of 1000 (val, test and ood hold about 400 worlds each),
training keeps the train worlds of the first 1000, and the generator makes
the rare cases on purpose.

**Where the cases are lost** (train of the run above, weight 0.5, 700
worlds, counted from the files). A world has 2.6 one-hop questions out of a
trap: 0.8 on a link, 1.8 on a number. A turned question takes a denial
drawn among all those left, whatever the case it makes, so the cases come
in the proportions of the world: 106, 338, 205 and 47 for the four that ask
a denial. And nothing makes a plain question meet a denial: 48 and 35
happen to.

**The change.** A question that is turned draws its case first, evenly
among those its world can still make with or without an answer as the
question had (three cases each way), then the fact that makes it. The two
plain cases are written as plain link questions, on purpose. Nothing else
moves: a world keeps its questions and as many go unanswered, shape by
shape.

**Rule.** Unchanged: tells within 10 points on train (those of predictions
3 and 4; 5 and 6 stay the step's known limits), and 100 questions per case
on val. The weight retained is the lowest of 0.25, 0.5 and 0.75 that gives
every case its 100 on val of the 4000 worlds; none retained if 0.75 does
not.

**Check of the measure before it is read**: at weight 0 on the 4000
worlds, the `plain` level's answerable share must be the generator guard's
own number for one-hop questions out of a trap (64.5 % on train of the
first 1000), within a point.

### Predictions

12. At 0.5 on val of 4000 worlds, the smallest case holds at least 60
    questions (it would hold about 8 without the change). 65 %
13. At 0.75 every case holds at least 100 on val. 50 % (the cases that
    need the plain link unstated depend on how many subjects have one, 27 %
    of links, and on the pairing rule)
14. The six cases on train at 0.5 are within a factor of two of each other
    (they span 35 to 338 today). 55 %
15. Tells 3 and 4 stay within 10 points at the retained weight. 70 %
16. Tell 5 gets worse, not better: more one-hop link questions asked plain
    on purpose are out of a trap, so the trapped share among the plain
    link questions left by chance rises. 60 %
17. At weight 0 the files are byte-identical to today's (the digests do not
    move). 97 %

### Before the measure: 6000 worlds, not 4000 (written 2026-12-25 17:27)

While the odds of the cases were set, on 300 train worlds counted by the
generator's own test, one number came out that the plan above had not
counted: a world has 0.93 one-hop question without an answer and out of a
trap, for three cases that abstain. At a weight of 0.75 the smallest case
holds 55 questions in 300 worlds, so about 73 on a val of 400 worlds:
prediction 13 was lost before its measure, by arithmetic.

Decided with Franck the same day: the evaluation splits come from **6000**
worlds (about 600 each for val, test and ood; about 110 for the smallest
case). The rule is unchanged: 100 questions per case on val. Training keeps
the train worlds of the first 1000.

What the counts on those 300 train worlds were, at the odds retained
(8, 3, 2 with an answer; 8, 2, 2 without), so that the measure below is not
read as if nothing had been seen:

| weight | alone | beside plain | plain beside | plain only | neither | plain, denial only |
|---|---|---|---|---|---|---|
| 0.5 | 34 | 56 | 131 | 35 | 24 | 54 |
| 0.6 | 47 | 95 | 138 | 51 | 48 | 49 |
| 0.75 | 88 | 132 | 135 | 62 | 72 | 55 |

Predictions 12 to 14 were written for 4000 worlds and stay as written.
Restated for val of the 6000 worlds, after those counts:

18. At 0.75 every case holds at least 100 on val. 70 %
19. At 0.5 at least one case holds under 60 on val. 80 %
20. The weight retained is 0.75. 65 %

### Before the measure, again: the draw changed (written 2026-12-25 17:43)

The odds above failed a guard the generator already had: among questions
asking a denial, 41 % had no answer against 35 % for one-hop questions (300
train worlds, 0.75). A link beside its denial is easier to make with an
answer than without, so the plain kind took more of the questions with an
answer, and "not" said "no answer" a little. The draw is now in two steps,
the same with and without an answer: the kind first (a denial asked, or a
link; a half each, and a kind is open only when the world can make it both
ways), then the case within the kind (odds 8 to 3 for the denial alone
against beside its plain fact, 8 to 2 for neither stated against the plain
fact only). The guard holds again.

Counts seen on the same 300 train worlds at 0.75 with that draw: 74 alone,
144 beside plain, 125 plain beside, 61 plain only, 58 neither, 63 plain
with its denial only. Predictions 18 to 20 stay as written.

### Before the measure, a third time: two tells found by review (written 2026-12-25 19:04)

An independent review of the generator (commit 80fddcd), on corpora of its
own, found what the measure below would also have shown:

- a plain question on a guild's link had an answer 58 % of the time against
  70 % for a person's (a guild leaves one fact of three unstated, a person
  one of four, so guilds filled the case "the link asked, only its denial
  stated");
- "not" still leaned to "no answer": 63.5 % answerable against 67.3 %, the
  kinds a world can make having been settled once per world while the
  questions with an answer, more numerous, ran out of cases first.

The kind is now drawn among those the world can still make both ways at
each question, and a guild's link is a kind apart from a person's (odds of
3 for a denial, 3 for a person's link, 1 for a guild's). Code: 38c63f3.
The 6000 worlds generated at 80fddcd are discarded and generated again.

Counts seen on 300 train worlds at 0.75 with that draw: 65 alone, 152
beside plain, 126 plain beside, 66 plain only, 56 neither, 61 plain with
its denial only. Predictions 18 to 20 stay as written. One more tell is
added to part A, with the same rule (within 10 points on train): the share
of answerable questions among the plain one-hop link questions, a person's
against a guild's.

21. That tell holds at the retained weight. 75 %

### Part A on 6000 worlds, read 2026-12-25 19:34

Data: `--seed 42 --worlds 6000`, the recipe of `just gen`, weights 0, 0.25,
0.5 and 0.75; worldgen 38c63f3 (PR 241); `shares.py` of this folder
(63a86c0) with `docta_eval.polarity` of dev 23d55cc. Protocol pushed at
19:33 before the run.

**Check of the measure.** At weight 0 the `plain` level reads 65.7 %
answerable on train. The check asked for the guard's 64.5 % within a
point: 1.2, so it fails by its letter. The 64.5 % is that of the first 1000
worlds, where this script read exactly 64.5 before the run; 65.7 is the
same rate on six times the worlds. The check should have named the same
worlds; the measure is taken as sound.

Questions per case (alone, beside plain, plain only, neither, plain beside,
plain with its denial only; then plain and other):

| weight, split | alone | beside | plain only | neither | plain beside | denial only | plain | other |
|---|---|---|---|---|---|---|---|---|
| 0.25 val | 7 | 38 | 13 | 6 | 66 | 30 | 1436 | 3957 |
| 0.5 train | 377 | 1040 | 421 | 278 | 1026 | 549 | 7149 | 26951 |
| 0.5 val | 45 | 189 | 58 | 40 | 168 | 90 | 1006 | 3957 |
| 0.75 train | 957 | 2277 | 870 | 723 | 1595 | 874 | 3544 | 26951 |
| 0.75 val | 132 | 335 | 129 | 111 | 259 | 124 | 506 | 3957 |
| 0.75 test | 142 | 315 | 127 | 121 | 239 | 119 | 474 | 3818 |
| 0.75 ood | 148 | 302 | 138 | 98 | 219 | 111 | 476 | 3809 |

Tells on train (answerable shares, then the two known limits):

| weight | plain | denial asked | denial asked: plain stated / not | plain asked, denial stated | link: person / guild | trapped: plain / denial | denial stated: under a lie / others |
|---|---|---|---|---|---|---|---|
| 0 | 65.7 % | | | | 65.7 / 64.4 | 19.6 % / | |
| 0.25 | 65.8 % | 68.9 % | 72.5 / 59.8 | 62.9 % | 65.5 / 64.4 | 19.1 % / 0 | 21.6 / 49.9 |
| 0.5 | 65.5 % | 67.0 % | 71.2 / 57.6 | 65.1 % | 65.4 / 64.4 | 19.1 % / 0 | 27.2 / 49.9 |
| 0.75 | 64.8 % | 67.0 % | 72.4 / 57.0 | 64.6 % | 65.0 / 63.2 | 19.9 % / 0 | 24.7 / 50.0 |

Predictions:

12. Fails: at 0.5 the smallest case holds 40 on val of 6000 worlds, so
    fewer still on 4000.
13. Not measured on 4000 worlds; two thirds of the 0.75 counts above give
    74 for the smallest. Lost by arithmetic, as written before the run.
14. Fails: the cases on train at 0.5 span 278 to 1040.
15. **Fails on tell 4.** Asked polarity holds (64.8 against 67.0 at 0.75),
    and so does the plain fact asked beside its denial (64.6 against 64.8).
    But among questions asking a denial, 72 % have an answer when the plain
    fact is stated and 57 % when it is not: 15 points, at every weight.
    The odds of the cases within the kind are not the same with and
    without an answer (2277 to 957 with, 870 to 723 without), so whether
    the plain fact is stated says something of the answer.
16. Fails: the trapped share of plain one-hop link questions does not rise
    (19.6 % at 0, 19.9 % at 0.75). It was 32 % at 0.5 with the first
    generator, which turned plain link questions away and left the trapped
    ones.
17. Holds (the digests do not move; the review compared the files).
18. Holds: 111 for the smallest case on val at 0.75. On ood one case holds
    98.
19. Holds: 40 at 0.5.
20. Not yet: 0.75 has the counts, and fails tell 4.
21. Holds: 65.0 against 63.2 at 0.75.

**Reading by the rule: no weight is retained yet.** Tell 4 is a fault of
the draw and is treated first: whether the plain fact is stated becomes
part of the kind, drawn the same way with and without an answer, instead of
odds that differ between the two. Tells 5 and 6 fail as known. Then part A
is run once more on the same recipe.

### Part A once more: tell 4 treated (written 2026-12-25 19:57, before the run)

Where tell 4 came from, measured before the change: the worlds themselves
are even (on 1500 train worlds at 0.75, the plain fact is unstated for
25 % of the stated denials and for 25 % of those kept out). The draw was
not, twice over:

- a question without an answer often asks the one link its subject leaves
  unstated; free to be turned on its own link, it found "neither stated"
  where a question with an answer found that link taken;
- questions with an answer are about twice as many, so the scarce case
  "the denial alone" ran out sooner on their side than "neither stated" on
  the other.

Two changes (code 1a496d7): no question is turned on a link a question of
its world rests on, itself included; and of a subject's two denials, the
one that denies an unstated link is kept out 35 times in 100 (the share of
one-hop questions without an answer) instead of 50. Two guards were
written first and failed: 70 % against 56 % for tell 4 on 1500 train
worlds, 48 % for the share kept out.

Seen on 300 train worlds at 0.75 while doing it: 68 alone, 126 beside, 81
plain only, 49 neither, 143 plain beside, 51 plain with its denial only;
tell 4 within 4 points on 1500 train worlds. The 6000 worlds of 38c63f3
are generated again.

22. Tell 4 holds at 0.75 on train: within 10 points, and within 5. 75 %
23. Tell 3 and the person and guild tell still hold. 80 %
24. The plain fact asked beside its denial moves, since a denial is now
    stated more often when its link is not: still within 10 points. 65 %
25. Every case holds at least 100 on val at 0.75. 50 % ("neither" was 111
    and the change takes some: 49 in 300 worlds is 98 in 600)

### Part A on 6000 worlds, second reading (2026-12-25 20:28)

Data: same recipe, weights 0, 0.5 and 0.75; worldgen 1a496d7; protocol
pushed at 20:25 before the run.

| weight, split | alone | beside | plain only | neither | plain beside | denial only | plain | other |
|---|---|---|---|---|---|---|---|---|
| 0.5 train | 442 | 877 | 479 | 180 | 1109 | 612 | 7141 | 26951 |
| 0.5 val | 58 | 167 | 74 | 28 | 175 | 94 | 1000 | 3957 |
| 0.75 train | 1160 | 1844 | 1011 | 544 | 1786 | 925 | 3570 | 26951 |
| 0.75 val | 177 | 262 | 172 | 58 | 275 | 137 | 515 | 3957 |
| 0.75 test | 164 | 274 | 165 | 76 | 266 | 135 | 457 | 3818 |
| 0.75 ood | 162 | 273 | 164 | 70 | 231 | 122 | 470 | 3809 |

Tells on train:

| weight | plain | denial asked | denial asked: plain stated / not | plain asked, denial stated | link: person / guild | trapped: plain / denial | denial stated: under a lie / others |
|---|---|---|---|---|---|---|---|
| 0 | 65.7 % | | | | 65.7 / 64.4 | 19.6 % / | |
| 0.5 | 65.8 % | 66.7 % | 64.7 / 71.1 | 64.4 % | 65.4 / 64.7 | 18.4 % / 0 | 25.2 / 50.0 |
| 0.75 | 65.4 % | 65.9 % | 64.6 / 68.1 | 65.9 % | 66.9 / 62.9 | 18.2 % / 0 | 23.7 / 50.0 |

Predictions:

22. Holds: 64.6 against 68.1 at 0.75, 3.5 points.
23. Holds: asked polarity 65.4 against 65.9; person 66.9 against guild
    62.9.
24. Holds: 65.9 against 65.4.
25. **Fails**: "neither stated" holds 58 questions on val (76 on test, 70
    on ood). Keeping the denial of an unstated link out 35 times in 100
    instead of 50 is what closed tell 4, and it halves that case. The five
    others hold 137 to 275.

**What was tried after this reading and not kept**, on 300 and 1500 train
worlds: the same odds for both pairs of cases (8 to 3), and stronger odds
for the scarce cases with more questions on a denial. Each raised
"neither" by a few questions and reopened tell 3 or tell 4 beyond the
guards (62 against 66 answerable). The cases and the tells pull on the same
few subjects; the generator stays at 1a496d7.

**Reading by the rule.** At 0.75 every tell that is not a known limit
holds within 4 points. Five cases of six are readable on val. The sixth,
a denial asked with neither it nor its plain fact stated, holds 58: by the
rule as written the arm is not launched. About 10 500 worlds would give it
its 100. This is put to Franck before anything else: more worlds, or that
case read on 58 questions as a stated exception, written here before any
model is run.

### Decided with Franck (2026-12-25 20:32, before any model is run)

The case "a denial asked, neither it nor its plain fact stated" is read on
the questions it has: 58 on val, 76 on test, 70 on ood, so within about 13
points instead of 10. It is the least telling of the six: nothing is stated
of the relation either way, as for any question without an answer. The
rule of 100 questions stands for the five others, which hold 137 to 275 on
val. No more worlds are generated for it.

**Retained: a weight of 0.75 on 6000 worlds** (worldgen 1a496d7), training
on the train worlds of the first 1000. Tells 5 and 6 remain, as known: a
question asking a denial is never trapped (18 % of the plain one-hop link
questions are), and a denial is stated 24 % of the time for a link under a
false claim against 50 % elsewhere. The arm's reading must say so, and
the false denial as a trap is the step that removes them.

Part B (the rules we have) and part C (the floor that knows "not") follow
at this weight.

### Part B, read 2026-12-25 22:12

Data: the retained recipe (6000 worlds, weight 0.75), generated on the
Ryzen from dev ea9fd80; test (5355 questions) and ood (5301) loaded in a
database of its own; `docta_orchestrator.baseline` then `docta_eval`.
Accuracy for the cases with an answer, abstention recall for those
without, in percent, test then ood.

| model | denial alone | denial beside plain | plain beside denial | denial, plain only | denial, neither | plain, denial only | plain | other |
|---|---|---|---|---|---|---|---|---|
| questions (test) | 164 | 274 | 266 | 165 | 76 | 135 | 457 | 3818 |
| always_abstain | 0 | 0 | 0 | 100 | 100 | 100 | 0 / 100 | 0 / 100 |
| keyword, test | 65 | 55 | 29 | 0 | 0 | 0 | 66 / 11 | 30 / 13 |
| rule_evaluate, test | 65 | 55 | 29 | 0 | 0 | 100 | 66 / 100 | 25 / 94 |
| majority, test | 65 | 55 | 95 | 0 | 0 | 100 | 95 / 100 | 27 / 94 |
| challenge, test | 65 | 55 | 95 | 0 | 0 | 100 | 95 / 100 | 28 / 99 |
| every rule model, ood | 91 | 85 | 35 | 0 | 0 | 0 | 63 / 7 | 29 / 14 |

Predictions:

8. Holds: `always_abstain` reads 100 where a case abstains and 0 where
   it answers. The table is wired right.
9. Holds for `keyword`: 65 on the denial alone (at least 60), 0 where it
   should abstain (under 20), 55 and 29 where two names are to choose from
   (between 25 and 75).
10. **Fails on two of three.** `rule_evaluate` does not abstain on a
    question asking a denial: 65 and 55 where there is an answer, 0 of
    abstention where there is none, the scores of `keyword` to the digit.
    A wording the rule does not know sends it to the keyword model, which
    was forgotten when the prediction was written (given 90 %). It does
    abstain when a plain question meets only its denial (100, predicted at
    least 95). And beside its denial the plain answer falls to 29 against
    66 on the plain level, not within 5 points: the rule judges "enough"
    from the plain sentence, then the answer is taken by the keyword model,
    which prefers the denying sentence.
11. Not measured: no run of the same worlds at weight 0.

**What this says for the floor and for the arm.**

- A question asking a denial has no rule at all: every model answers the
  name beside the subject. Where only the plain fact is stated that is the
  wrong city or guild every time (0 of abstention on 165 and 76
  questions). This is the trap a core must not fall in, and the number a
  trained core has to beat is 0.
- Reading by template already keeps the plain answer apart from its
  denial: `majority` and `challenge` hold 95 beside a denial, their
  plain level. The floor that knows "not" has the same to do for the
  denial asked.
- On ood nothing is read by template, as designed, and the keyword model
  scores 91 and 85 on a denial asked and stated: the denying sentence
  shares the question's "not". A core that scores high there has not shown
  it binds polarity; the cases that abstain show it (0 for every rule).

## Part C: the floor that knows "not" (written 2026-12-25 23:29, before it is run on the data of part B)

`PolarityModel` (branch `negation-floor`): the `challenge` rules, plus
one. A seen question on a denial is answered by the first sentence read
that denies that subject's link in a seen form, and is not found without
one. It reads the seen denying forms only, which worldgen now exports
beside the plain ones. Run on the data and the database of part B, test
and ood, with the seven other models.

**The measure moves**: its own tests read every seen denial of a generated
corpus back to its fact and understand every seen question on a denial,
none of val's or ood's; and part B shows the same columns at 0 and 100 for
`always_abstain`.

### Predictions

26. Test, a denial asked and stated: at least 90 % right in both cases
    (65 and 55 for every rule today). 70 %. What is lost is the search: a
    question answered only when its denying sentence is among the five
    excerpts read.
27. Test, a denial asked and not stated: abstention recall at least 98 %
    in both cases (0 today). 90 %
28. Test, everything else is `challenge` to the digit: 95 beside a
    denial, 100 where only the denial is stated, the `plain` and `other`
    levels. 90 %
29. Ood: `challenge` to the digit in every column (91, 85, 35, 0, 0, 0),
    its forms being none the rule knows. 90 %

## A premise corrected: the recipe of record has 20 000 worlds (written 2026-12-25 23:31)

Everything above was measured on the recipe of `just gen`: 1000 worlds,
then 6000, no wording option. The loop is not trained on that. Its recipe
(`recipes/loop.toml`) generates **20 000 worlds** with every wording
option of the earlier steps, so val, test and ood hold about 2000 worlds
each, three times the 600 that were "decided" to reach 100 questions a
case. I had not read the recipe before sizing the splits. Two things
decided with Franck on that wrong premise fall:

- "6000 worlds, training on the train worlds of the first 1000": the arm is
  the recipe of record plus `--negation-weight 0.75`, nothing else.
- "the case neither stated is read on 58 questions": on 2000 val worlds it
  should hold about 190. The exception is not needed, if the measure below
  confirms it.

What stands: the generator (dev ea9fd80), the tells and their rule, the
weight of 0.75, parts B and C as readings of the rules on the simple
recipe.

### Part A on the recipe of record (before the measure)

`shares.py` on the recipe's own arguments, 20 000 worlds, at weights 0 and
0.75. The options it adds could move what was measured: openers and joined
sentences change where a denial can be hosted, the added question wordings
are not taken by a plain question written on purpose, and `--mention-rate
0` removes sentences.

**Check of the measure first**: at weight 0 no case, and the `plain`
level's answerable share within 2 points of the simple recipe's 65.7 %.

30. Every case holds at least 100 questions on val; "neither stated"
    between 130 and 260. 80 %
31. Tells 3, 4 and the person and guild tell stay within 10 points on
    train; each within 5. 65 % (never measured with the wording options)
32. The plain fact asked beside its denial stays within 10 points of the
    plain level. 75 %
33. Tells 5 and 6 fail as known, by gaps like those of the simple recipe
    (18 points, and 24 % against 50 %). 80 %

If 30 to 32 hold, the arm's rule and predictions are written below and the
arm is launched; if one fails, nothing is launched and it is discussed
with Franck in the morning, as agreed.

### Part A on the recipe of record, read 2026-12-26 00:09

Data: `recipes/loop.toml`'s own arguments, 20 000 worlds, weights 0 and
0.75; worldgen of dev ea9fd80; protocol pushed at 00:08 before the run.

**Check of the measure**: at weight 0 no case, and the `plain` level reads
65.4 % answerable on train (65.7 on the simple recipe).

| 0.75, split | alone | beside | plain only | neither | plain beside | denial only | plain | other |
|---|---|---|---|---|---|---|---|---|
| train (125 721 questions) | 3791 | 6044 | 3442 | 1737 | 5848 | 3119 | 11692 | 90048 |
| val (19 026) | 592 | 873 | 580 | 238 | 917 | 448 | 1799 | 13579 |
| test (17 307) | 503 | 888 | 474 | 226 | 814 | 432 | 1491 | 12479 |
| ood (17 946) | 557 | 863 | 529 | 258 | 814 | 437 | 1668 | 12820 |

Tells on train at 0.75: asked polarity 65.4 against 65.5; a denial asked
with its plain fact stated or not, 63.7 against 68.6; the plain fact asked
beside its denial 65.2 against 65.4; a person's link against a guild's,
66.3 against 63.3. Trapped: 18.3 % of the plain one-hop link questions,
none of those asking a denial. A denial stated: 22.3 % under a lie, 49.9 %
elsewhere. 28.6 % of the sources state a denial.

30. Holds: every case over 100 on val, "neither stated" at 238.
31. Holds: 0.1, 4.9 and 3.0 points.
32. Holds: 0.2 point.
33. Holds: 18 points, and 22 % against 50 %.

**The three steps agreed with Franck pass on the recipe the loop is
trained on**: the floor is written and reviewed, the tells and the counts
hold with every wording option, and the arm's rule and predictions are in
`experiments/negation-arm/PREDICTIONS.md`. The arm is launched.

### Part C, read 2026-12-26 00:54

`PolarityModel` at 6a52116 (`just test` on the Ryzen: exit 0), on the data
and the database of part B. Accuracy where a case has an answer,
abstention recall where it has none, in percent.

| test | denial alone | denial beside plain | plain beside denial | denial, plain only | denial, neither | plain, denial only | plain | other |
|---|---|---|---|---|---|---|---|---|
| keyword | 64.6 | 54.7 | 28.6 | 0 | 0 | 0 | 66.1 / 11.1 | 30.1 / 13.3 |
| challenge | 64.6 | 54.7 | 95.1 | 0 | 0 | 100 | 94.7 / 100 | 28.4 / 98.6 |
| **polarity** | **95.7** | **94.9** | 95.1 | **100** | **100** | 100 | 94.7 / 100 | 28.4 / 98.6 |

On ood the three models read 91.4, 85.0, 35.5, 0, 0, 0, then 62.6 / 7.3
and 29.0 / 13.8: the same line for each.

26. Holds: 95.7 and 94.9 where a denial is asked and stated.
27. Holds: 100 and 100 where it is asked and not stated.
28. Holds: `challenge` to the digit everywhere else.
29. Holds: `challenge` to the digit on ood.

**The floor.** On seen forms a hand-written rule that knows "not" is right
on every case, 95 or 100. On held-out forms it knows nothing and does what
the keyword model does, the three cases that abstain at 0. That is the
line a trained core has to cross on val and on ood: abstain where only the
other polarity is stated, in forms it never saw.
