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
