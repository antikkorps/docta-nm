# compare-names: a comparison searches each name it weighs

Written 2026-12-24, before any code of the change.

## Why

In the retained loop (`experiments/narrow-judged`), comparisons stay near
82 % on `val` and 80 % on `test` and `ood` whatever the Evaluate core. On
`val`, seed 1, nearly every answerable comparison that ends as not found
was handed one of its two sources only: the search returned the other
option's source for none of its five hits, and the core, rightly, did not
answer. By what is compared, answered with both sources found against
abstained with one: births 90 and 5 %, members 82 and 13, heights 80 and
16, foundings 78 and 16, populations 77 and 17, elevations 64 and 30.

A comparison is searched once, with the whole question. The names it
weighs are in the question; Plan can search each.

## Measure before the change (no model)

`recall.py` on `val`, 4,217 answerable comparisons, five hits a query:

| queries | both sources returned | sources read, mean |
|---|---|---|
| the question | 85.2 % | 5.0 |
| the question, then each name | 99.4 % | 5.8 |
| the question, then the question with each name appended | 85.2 % | 5.0 |

By what is compared, the question alone then with the names: births 95 to
99, heights 84 to 100, foundings 82 to 99, elevations 69 to 99,
populations 81 to 100, members 87 to 99. Appending a name to the question
changes nothing: the name is already among its words.

## The change

For a question that weighs two names (`compared`), Plan's first round asks
three queries: the question, then each name alone. Nothing else moves: one
round, the same five hits a query, sources already read are not read
twice, the question's own hits come first. No core is retrained. Which
names a question weighs is read from its wording by code, as today.

What it could cost: the cores then judge and read 5.8 sources on average
where they were trained on five, and a source about a name may state
another number of the same kind. An unanswerable question shaped as a
comparison lacks one fact in every source, so more sources can only add
chances of a false answer there.

## What runs

The retained loop (the third arm's Evaluate cores, the tour's Read cores,
`--confront read`), `dev`'s code with the change, on `val`, five seeds.
Reference: the same loop without the change (c54885e), read in
`experiments/narrow-judged`, core_net, medians: overall 84.8, abstention
F1 87.7, chains 84.7, retrieve 87.1, comparisons 82.8, traps 80.8. With
`outcomes.py`, seeds 1 to 5: answerable comparisons wrong 25, 29, 61, 20,
41 of 4,217; unanswerable questions shaped as a comparison answered 41,
39, 37, 34, 48 of 2,069.

## Rule

The change goes to a pull request if, core_net, `val`, five seeds:

- comparisons gain 8 points or more on the median, and on each seed;
- chains and retrieve are within 0.1 point of the reference on each seed
  (the change does not touch them: more would be a bug);
- abstention F1 is not under the reference on the median, traps not more
  than 0.5 point under;
- unanswerable questions shaped as a comparison answered: the median not
  over 60 (39 today);
- answerable comparisons wrong: not over 2 % on any seed (84 of 4,217;
  0.5 to 1.4 % today).

If it holds, `test` is read once with the same code. `ood` is not read
again here: that is a separate decision.

## Predictions (odds)

Set higher than this month's habit: fifteen in a row held at 40 to 80 %.

1. Comparisons, median at 92 or more. 70 %
2. Comparisons, 90 or more on each seed but seed 2, which keeps its birth
   wording. 75 %
3. Seed 2's comparisons under the four others by 4 points or more. 70 %
4. Overall, median at 86.8 or more (comparisons are 22 % of `val`). 75 %
5. Chains and retrieve within 0.1 point on each seed. 90 %
6. Unanswerable questions shaped as a comparison answered: median 60 or
   under. 70 %
7. Answerable comparisons wrong: 2 % or under on each seed. 70 %: seed 3
   is at 1.4 % today.
8. The whole rule holds. 60 %

## Reading on `val` (five seeds, commit d12cba3)

core_net, reference → with the change, then each seed:

| | median | by seed |
|---|---|---|
| overall | 84.8 → 89.3 | 88.8, 87.4, 89.3, 90.1, 90.1 |
| abstention F1 | 87.7 → 91.4 | 90.5, 89.3, 91.4, 91.5, 91.4 |
| chains | 84.7 → 84.7 | identical on each seed |
| retrieve | 87.1 → 87.1 | identical on each seed |
| comparisons | 82.8 → 96.6 | 97.9, 88.9, 95.0, 96.6, 98.1 (before: 84.3, 75.6, 81.4, 82.8, 84.4) |
| traps | 80.8 → 80.8 | identical on each seed |

Answerable comparisons (4,217), abstained: 688, 1,002, 723, 706, 617 →
63, 438, 149, 127, 41. Wrong: 25, 29, 61, 20, 41 → 25, 31, 63, 18, 41.
Unanswerable questions shaped as a comparison (2,069) answered: 41, 39,
37, 34, 48 → 53, 46, 38, 44, 59 (median 39 → 46).

The rule holds on every line: comparisons gain 13.3 to 13.8 points on
each seed; chains, retrieve and traps do not move by one question; F1
rises; the unanswerable answered stay under 60 on the median; no seed is
over 2 % wrong (63 of 4,217 at most).

Predictions: 8 of 8 held (96.6 for 92; 95.0 at least outside seed 2;
seed 2 6.1 points under the lowest other; overall 89.3 for 86.8; chains
and retrieve identical; 46 for 60; 1.5 % at most; the rule). Twenty-three
in a row: the odds are still too low, and the next ones are set tighter.

What stays: seed 2 still abstains on 438 comparisons, its birth wording;
the search no longer explains it. Unanswerable comparisons answered rise
by 7 on the median: with both sources read, a few more missing values
are answered.

## `test`, read once (written before the run ends)

Same code, five seeds, started at 13:13 on 2026-12-24. Reference on
`test` (the retained loop): overall 83.7, F1 86.9, chains 83.1, retrieve
87.9, comparisons 80.0 (80.0, 76.9, 79.8, 80.7, 80.0), traps 82.5;
answerable comparisons (3,912) wrong 54, 178, 69, 52, 56; unanswerable
comparison-shaped answered 80, 83, 89, 104, 87.

1. Comparisons, median at 93 or more. 75 %
2. Comparisons gain 10 points or more on each seed. 75 %
3. Chains, retrieve and traps identical on each seed. 95 %
4. Overall, median at 86.7 or more. 75 %
5. Unanswerable comparison-shaped answered: median 105 or under. 70 %
6. Wrong answerable comparisons: seed 2 stays the highest and over 2 %
   (78 of 3,912); the four others stay at 2 % or under. 65 %
7. Seed 2's comparisons under the lowest of the four others by 1.5
   points or more. 65 %
