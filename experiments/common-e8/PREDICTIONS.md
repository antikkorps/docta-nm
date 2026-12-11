# common-e8: vocabulary step 1, common forms at 0.25 (2026-12-08)

Decided by Franck 2026-12-08 (D1-D3; real text is a must, issue #133).
Written before the data is generated and before launch.

Only change against frames-e8-gpu: the training data, regenerated with
`--common-weight 0.25` (PR #135, merged dev) on top of step 4's settings:
seed 42, 20,000 worlds, split 0.7/0.1/0.1/0.1, frames 0.25, mentions 0.
Into the session scratchpad step-common, loaded into a database of its own
(docta_vocab), never data/ nor the docta database. Recipe as frames-e8-gpu:
`fit --epochs 8 --overlap --keep-epochs --clip 1.0 --decay --name-runs
--dropout 0.2 --weight-decay 0.1`, warmup 4000, seeds 1-3 one after the
other, `--device mps --threads 2`. Reference: frames-e8-gpu (same machine,
same device). Val and ood are byte for byte step 4's (forms are seen
wording only): val is the same text in both arms.

## Criteria, fixed before launch, each seed, kept epoch (AUC)

1. val founding comparisons > 0.9
2. test comparisons > 0.95 in every family, elevation named
3. val height comparisons >= 0.97
4. the carrier word is read
Three-seed rule, no waiver; the last epoch beside the kept one.

## Also measured (not a pass line)

- Vocabulary: words seen in at least 20 train worlds, and the share of the
  real-text probe they handle (cities, languages), against step 4's 228
  words and 62.3% / 51.4%.
- Test balanced accuracy on its own test against frames-e8-gpu's.

## Predictions (mine)

- All three seeds pass lines 1-3: 3 in 5 (step 4 passed with 3; the forms
  add wordings to read, not a new trap like mentions).
- Median val accuracy within 2 points of frames-e8-gpu's (82.2): 3 in 5
  (val is unchanged; train is more varied).
- The vocabulary grows by 5 to 10 words and the probe coverage by 1 to 3
  points: 3 in 5. The step is about words the core can read, not yet a
  score on real text.

## Reading (2026-12-09, ~03:55; ood read once)

Data built 21:17-22:24 (dev 2da5535, --common-weight 0.25; val and ood
byte-identical to step 4's), trained 22:25-03:25 on the GPU (epochs 12-13
min, GPU memory steady at 13 GB, no stop). Kept epochs: s1 8, s2 6, s3 6
(val accuracy 83.0, 82.2, 81.5; frames-e8-gpu 80.9, 82.2, 84.1).

| Line | s1 (e8) | s2 (e6) | s3 (e6) |
|---|---|---|---|
| 1. val founding comparisons > 0.9 | 0.969 | 0.995 | 0.994 |
| 2. test comparisons > 0.95, weakest family | 0.994 elevation | 0.994 birth | 0.994 birth |
| 3. val height comparisons >= 0.97 | 1.000 | 1.000 | 1.000 |
| 4. carrier word, compare population, as written -> swapped | 0.99 -> 0.25 | 0.97 -> 0.25 | 0.94 -> 0.22 |

All three seeds pass lines 1-4: the arm passes the three-seed rule.

Balanced accuracy weighted over families (n > 10):

| | s1 | s2 | s3 |
|---|---|---|---|
| val (same text as step 4) | 83.0 | 82.2 | 81.5 |
| test (with common forms) | 84.7 | 86.5 | 85.1 |
| ood | 83.7 | 84.5 | 82.6 |
| frames-e8-gpu on val | 80.9 | 82.4 | 84.3 |
| frames-e8-gpu on its own test | 81.5 | 84.5 | 85.1 |
| frames-e8-gpu on this test | 79.8 | 83.5 | 82.8 |

Median val 82.2 against 82.4; median test 85.1 against 84.5. The
reference loses 1-2 points on the common forms; the new arm reads them.
One weak spot, not a pass line: s2's val population comparisons, AUC 0.672
(0.821 at its last epoch), the other two seeds 0.996-0.997.

Vocabulary (words in at least 20 train worlds): 233 against 228, the five
new words being been, considered, reported, s, there. Real-text probe
handled: cities 63.5% (62.3%), languages 52.1% (51.4%).

Predictions: all three pass lines 1-3 (3 in 5): right. Median val within 2
points of frames-e8-gpu (3 in 5): right (-0.2). Vocabulary +5 to 10 words
and probe coverage +1 to 3 points (3 in 5): words right (+5), coverage
right for cities (+1.2), short for languages (+0.7).
