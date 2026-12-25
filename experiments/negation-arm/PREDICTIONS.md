# negation-arm: the loop trained on worlds that deny

Written 2026-12-26 00:09, before any data of the arm exists. Design:
`docs/design-negation.md`. Calibration, with no model:
`experiments/negation-calibration/PREDICTIONS.md`.

## What is run

`experiments/negation-arm/recipe.toml`: the loop of record
(`recipes/loop.toml`) as it stands, every core retrained on five seeds,
with one change, `--negation-weight 0.75`, and read on val only. Code:
branch `arm-recipe`, commit f5cc95a or its tested successor named in the
launch note (dev ea9fd80, plus a pipeline that lets a recipe without
recorded sums keep its data's digests with the run). Root:
`/Volumes/dd_mac/runs/negation-arm`.

A negated fact is a fact of the world like another ("Orlan Teste does not
live in Brask"), stated in a source or kept out, and asked ("In which city
does Orlan Teste not live?"). A core has to bind polarity: answer the
denial from the denying sentence, and never from the plain one.

## Measure

The loop with its cores on val (about 2000 worlds, 19 026 questions),
medians over five seeds, read by parts: the six cases of
`docta_eval.polarity`, then the shapes the loop already had.

**The measure moves**: it gives 0 and 100 where `always_abstain` must, and
the scores the rules were predicted to have on the simple recipe
(calibration, part B). On val the denying forms are val's own, so no rule
reads them: the floors on this val are measured with the baseline models
before any core's score is read, and written below.

Questions per case on val: 592 (the denial asked, it alone stated), 873
(both stated), 580 (only the plain fact stated), 238 (neither), 917 (the
plain fact asked, both stated), 448 (only its denial stated); 1799 plain
one-hop questions and 13 579 others.

## Reference

The loop retained on 2026-12-24 (`experiments/narrow-judged`), val,
medians of five seeds: overall 84.8, chains right 84.7, retrieve right
87.1, comparisons right 82.8, traps right 80.8, abstention F1 87.7.

## Rule

The arm is retained (negated facts enter the recipe of record) if, on val,
medians over five seeds:

1. **It does not answer a denial from the plain fact**: abstention recall
   of at least 60 % where a denial is asked and only the plain fact is
   stated (every rule: 0 on the simple recipe).
2. **It answers a denial that is stated**: at least 70 % right in each of
   the two cases, and over the best baseline model of this val in both.
3. **A denial beside it does not move a plain question**: right answers
   within 5 points of the plain one-hop level beside a denial, abstention
   recall within 10 points of it where only the denial is stated.
4. **Nothing already there is lost**: chains right at least 81.7,
   comparisons at least 79.8, traps at least 77.8 (the reference less 3
   points each).

If 1 or 2 fails, polarity is not bound and the arm is not retained; the
reading says which case and what the traces show, and the next arm is
designed from it. If only 4 fails, the weight is the first suspect and a
lower one is tried before anything else.

Known limits, not to be read as successes: a question asking a denial is
never trapped, and a denial is stated less often near a false claim
(calibration, tells 5 and 6). A core can learn "not means no trap"; the
trap scores are read with that in mind, and the false denial as a trap is
the step that removes it.

## Predictions (confidence after each)

1. The denial alone, right: at least 75 %. 55 %
2. The denial beside its plain fact, right: at least 60 %. 45 %. Two
   values are read for the same subject and relation; this is where
   polarity has to be bound.
3. A denial asked, only the plain fact stated, abstention: at least 60 %.
   40 %. The case every rule fails.
4. A denial asked, neither stated, abstention: at least 75 %. 60 %
5. The plain fact beside its denial, right: within 5 points of the plain
   level. 55 %
6. The plain fact asked, only its denial stated, abstention: within 10
   points of the plain level. 50 %
7. Chains within 3 points of 84.7. 60 %. Comparisons within 3 of 82.8.
   70 %. Traps within 3 of 80.8. 50 %
8. The rule holds on its four lines. 20 %
9. The five seeds agree: on the three cases of prediction 1 to 3, the
   spread between the lowest and the highest seed is under 15 points.
   50 %

## Launch note

Launched 2026-12-26 00:45 on the Mac, after the calibration's three steps
passed on the recipe of record (its part A on 20 000 worlds, read at 00:08)
and this file was pushed (6976044, `just test` on it: exit 0, 1453 passed).

- Code: branch `arm-recipe`, commit f5cc95a (`just test`: exit 0, 1455
  passed, 1 skipped). Recipe sha256 e59b8d37…f28c22.
- Command: `python -m docta_train.pipeline experiments/negation-arm/recipe.toml
  --root /Volumes/dd_mac/runs/negation-arm`; database `docta_retrain` on
  the Mac. Rerun the same command to resume.
- The worktree it runs from (`docta-nm-fixes`) is left untouched until it
  ends: the pipeline refuses to go on under another commit.

## Floors on this val

(the baseline models, measured before any core's score is read)

## Results

(none yet)
