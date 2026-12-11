# frames-e8: step 4, shared frames at 0.25, the reg-e8 recipe (2026-12-06)

Decided by Franck 2026-12-06 after the reg-e8 reading (option A). Written
before the data is generated and before launch.

Only change against reg-e8: the training data. Worlds regenerated at dev
05d4861 with --frame-weight 0.25 and --mention-rate 0 (step 4 of
docs/design-sentence-structures.md is "mentions off"; seed 42, 20,000
worlds, same split ratio), into the session scratchpad step4-frames, never
data/. Recipe: commit 045dadc, --epochs 8, dropout 0.2, weight decay 0.1,
--overlap --keep-epochs --clip 1.0 --decay --name-runs, warmup 4000 (default),
seeds 1, 2, 3 side by side, 1 thread each. Reference: reg-e8 (old data).

Note: the set built on 2026-12-05 (scratchpad step4-data) has mentions on
(generator default): it is step 5's data, not used here.

## Criteria, fixed before launch, each seed, at its kept epoch (AUC, on the new data)

1. val founding comparisons > 0.9
2. test comparisons > 0.95 in every family, elevation named
3. val height comparisons >= 0.97
4. the carrier word is read (design criterion: all three seeds, not the median)
One seed below on one line: the arm fails the three-seed rule. No waiver.
The last epoch is reported beside the kept one (reg-e8's s3 passed at 7 and
8 and failed at its kept epoch 5); it does not replace it.

## Readings planned (ood once)

- New arm on the new val/test/ood, and on the old data's val/test/ood (the
  questions reg-e8 was read on).
- reg-e8 checkpoints on the new test (framed sentences): what the old data
  left them leaning on.
- One-hop on val-held wordings (1hop:founded, 1hop:population, 1hop:birth,
  val against test): reg-e8 s3's symptom.
- Carrier word; chains.

## Predictions (mine)

- All three seeds pass lines 1-3: 2 chances in 5 (a seed taking off late
  has shown in every arm so far).
- Carrier word read by all three: 4 in 5.
- Val accuracy of each seed within 2 points of the same seed in reg-e8,
  when both took off on time. Frames change the sentences, not the question
  wordings: I do not expect them to cure one-hop on val-held question
  wordings (gap val/test on 1hop:founded narrows by more than half on the
  weakest seed: 1 in 4).
- reg-e8 checkpoints lose 1-4 points of balanced accuracy on the new test
  against the old test; the new arm loses less than 1 on the old test.
- ood within 2.5 points of test for every seed.
- Chains still hold more than half of the missing points.

## Rule for what follows (Franck, 2026-12-06 ~15:15, before any reading)

So that no night is lost: once this arm is read, step 5 (mentions on,
arm mentions-e8, data already built) is launched at once if step 4 degrades
nothing: s1 and s2 still pass lines 1-3 at their kept epoch and all three
seeds read the carrier word. Otherwise nothing is launched and Franck gets
the diagnosis.

Checked after generation: mentions are off (every "mention" is null); the
val and ood sources are identical to data/ (100%), the test sources 60%
identical (frames are written in train and test only).

## Rule for what follows, replaced (Franck, 2026-12-06 ~16:00, before any reading)

The GPU test (x3.8 on the M3) changed the calendar: after this arm is read,
the same arm is trained again on the GPU (models/frames-e8-gpu, its rule
written there), then step 5 runs on the GPU if the GPU arm stands for this
one, on the CPU otherwise. The condition on step 5 is unchanged: step 4
degrades nothing (s1 and s2 pass lines 1-3, carrier word read by all three).

## Reading (2026-12-07, ~11:40; ood read once)

Kept epochs: s1 8, s2 6, s3 8 (val 80.7, 81.2, 81.5).

| Line | s1 (e8) | s2 (e6) | s3 (e8) |
|---|---|---|---|
| 1. val founding comparisons > 0.9 | 0.994 | 0.995 | 0.971 |
| 2. test comparisons > 0.95, weakest family | 0.959 population | 0.970 elevation | 0.993 elevation |
| 3. val height comparisons >= 0.97 | 1.000 | 1.000 | 1.000 |
| 4. carrier word, population comparisons, as written -> swapped | 0.91 -> 0.61 | 0.97 -> 0.30 | 0.98 -> 0.28 |

All three seeds pass lines 1-3: the arm passes the three-seed rule. Carrier
word read by all three; s1 reads it less sharply than in reg-e8 (0.98 ->
0.22), as does its one-hop (0.87 -> 0.51).

reg-e8 s3's symptom is gone: val 1hop:founded 0.983 (reg-e8 s3: 0.501).

Balanced accuracy weighted over families (families over 10 examples):

| | s1 | s2 | s3 |
|---|---|---|---|
| new test | 81.2 | 80.4 | 84.1 |
| ood | 78.1 | 79.2 | 81.4 |
| old test (reg-e8's) | 80.6 | 79.9 | 83.8 |
| reg-e8 old test | 82.5 | 81.9 | 77.1 |
| reg-e8 ood | 80.6 | 79.9 | 75.1 |

ood is the same set on old and new data (its sources are identical).
Comparisons hold on ood (95.0, 94.8, 96.6); chains carry the gap (ood 2hop
58.3, 61.1, 63.1).

Predictions: all three pass lines 1-3 (2 in 5): yes. Carrier word read by
all three (4 in 5): yes. Val within 2 points of reg-e8 for seeds on time:
right (s1 80.7 vs 80.4, s2 81.2 vs 81.0). One-hop val/test gap on the
weakest seed narrows by more than half (1 in 4): yes, against my
expectation. New arm loses under 1 point on the old test: wrong, s1 and s2
lose about 2 (82.5 -> 80.6, 81.9 -> 79.9) while s3 gains 6.7. ood within
2.5 of test: right for s2 (1.2), wrong for s1 (3.1) and s3 (2.7).

Rule for what follows: step 4 degrades nothing by the rule's terms (s1 and
s2 pass lines 1-3, carrier read by all three). frames-e8-gpu launched at
once (11:43), step 5 after it. Open point for Franck: the ~2 points s1 and
s2 lose on the old test and on ood.

Rest of the reading (done 12:39):

- reg-e8 checkpoints on the new test (framed sentences), balanced
  accuracy against their own old test: s1 82.5 -> 77.2, s2 81.9 -> 78.9,
  s3 77.1 -> 73.9; comparisons 87.1, 91.2, 84.8, weakest family AUC 0.863,
  0.931, 0.740. Under frames, reg-e8 fails line 2 on every seed. Prediction
  (lose 1-4 points): right for s2 and s3, wrong for s1 (5.3).
  Read together with the old-test result above: frames-e8 loses ~2 points on
  the old wordings, reg-e8 loses 3-5 on the frames.
- Last epoch (8) beside the kept one: every seed passes lines 1-3 there
  too (s2 at 8: val founding 0.998, test comparisons weakest 0.995, height
  1.000; test balanced 83.3).
