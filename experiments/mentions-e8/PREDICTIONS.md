# mentions-e8: step 5, mentions on (1/3) over the frames (2026-12-06)

Written before frames-e8 is read. Launched only under the rule recorded in
models/frames-e8/PREDICTIONS.md.

Only change against frames-e8: the training data, scratchpad step4-data
(dev 05d4861, seed 42, 20,000 worlds, --frame-weight 0.25, --mention-rate
1/3, built 2026-12-05). Same recipe: 045dadc, 8 epochs, dropout 0.2, weight
decay 0.1, --overlap --keep-epochs --clip 1.0 --decay --name-runs, seeds
1-3 side by side, 1 thread each.

## Criteria, fixed before launch, each seed, kept epoch (AUC, on its own data)

1. val founding comparisons > 0.9
2. test comparisons > 0.95 in every family, elevation named
3. val height comparisons >= 0.97
4. the carrier word is read
Three-seed rule, no waiver; the last epoch reported beside the kept one.

## Predictions (mine)

- Mentions make val and ood harder too (they are written in every split):
  val accuracy of each seed 1-4 points under the same seed in frames-e8.
- All three seeds pass lines 1-3: 1 chance in 3.
- A sentence that only names the entity is taken for a statement about it
  less often than by frames-e8 read on this data: frames-e8 checkpoints lose
  3 points or more of balanced accuracy on this test, the new arm's gain
  sitting in "not enough" answers. 2 in 3.
- ood within 3 points of test.

## Device (2026-12-07, before launch)

frames-e8-gpu stood for frames-e8 (its rule, read 18:01): this arm trains
on the GPU (run-mentions-e8-gpu.sh, dev 81b9fba, --device mps --threads 2,
seeds one after the other) and its reference is frames-e8-gpu, not
frames-e8. Everything else above is unchanged.

## Restarts (2026-12-07, before any reading)

- ~19:30: the session's low-memory reaper killed the run (s1 at epoch 3).
  Resumed 19:48 from s1's last.pt (`fit --resume`).
- ~21:10: epochs took 27 min instead of 14; the training process held 17 GB
  of GPU memory (MPS cache) on a 16 GB machine, swap full. Stopped after
  s1's epoch 6 and resumed with the MPS cache capped
  (script run-mentions-e8-gpu-capped.sh). A hard cap of 8.3 GB, then
  11.8 GB, ran out of memory within minutes (21:14, 21:18; no epoch lost);
  resumed ~21:25 with no hard cap and the cache released past 5.9 GB
  (PYTORCH_MPS_HIGH_WATERMARK_RATIO=0.0, LOW=0.5). These settings change
  memory use, not the arithmetic. A resumed seed is not bit-identical to an uninterrupted one
  (the GPU's dropout generator is not saved: a resume seeds it afresh); s1 has
  been resumed twice. Noted for the reading, nothing else changes.
- ~21:40: `fit --resume --epochs N` adds N epochs; the 21:23 resume asked
  for 8 more (to epoch 14). Stopped during epoch 7 (nothing written past
  epoch 6); the script now asks for 8 minus the checkpoint's epoch. The
  19:48 resume had only reached epoch 6, inside the 8; the decay schedule
  is the fresh run's (8 epochs) and survives a resume.

## Night resumes (Franck, 2026-12-07 ~21:35, before any reading)

If the GPU arm stops on an error overnight, it is resumed on the GPU from
the last checkpoint (`fit --resume`), at most 3 times
(retry-mentions-e8-gpu.sh). A clean end starts nothing. Every resume is
noted here with the reading. (A CPU fallback written at ~21:30 was dropped
for this.)
At 21:50, after s1's epoch 7, the run was moved out of Claude Code
(night-2026-12-07.sh, own session) so its low-memory reaper cannot stop it;
the same 3 resumes, then the reading once the three seeds have 8 epochs.

## Franck's prediction (2026-12-07 ~22:35, s1 done at val 70.9, s2 and s3 not started)

s1 will be the weakest of the three seeds, because of the problems in its
run (three resumes, memory pressure). What would bear on it: s1 lowest on
val at the kept epoch (testable here); s2 and s3, run without a stop, near
frames-e8-gpu. The cause itself is not separable in this arm: a resume and
a late take-off look the same; only s1 trained again in one go would tell.

## Reading (2026-12-08, ~06:45; trained without error, read 04:42-05:20, ood once)

Seeds ended s1 22:12, s2 01:23, s3 04:42 (epochs 22-27 min). Kept epochs
(best val accuracy): s1 8, s2 7, s3 8 (val accuracy 70.9, 70.7, 77.2;
frames-e8-gpu 80.9, 82.2, 84.1).

| Line | s1 (e8) | s2 (e7) | s3 (e8) |
|---|---|---|---|
| 1. val founding comparisons > 0.9 | 0.745 | 0.888 | 0.952 |
| 2. test comparisons > 0.95, weakest family | 0.776 birth | 0.920 population | 0.927 population |
| 3. val height comparisons >= 0.97 | 0.940 | 0.907 | 0.965 |
| 4. carrier word, compare population, as written -> swapped | 0.75 -> 0.62 | 0.88 -> 0.54 | 0.86 -> 0.54 |

No seed passes lines 1-3 (s3 passes line 1 only): the arm fails the
three-seed rule. Last epoch the same (s2 at 8: val founding 0.915, test
weakest 0.937, height 0.904). Carrier word read more weakly than by
frames-e8-gpu (0.98-0.99 -> 0.28-0.30), barely by s1.

Balanced accuracy weighted over families (n > 10):

| | s1 | s2 | s3 |
|---|---|---|---|
| step-5 val | 70.8 | 70.6 | 77.1 |
| step-5 test | 70.1 | 82.9 | 82.3 |
| step-5 ood | 68.7 | 72.5 | 78.7 |
| frames-e8-gpu on step-5 test | 69.5 | 73.8 | 71.4 |
| frames-e8-gpu on its own test | 81.5 | 84.5 | 85.1 |

What it shows: mentions are hard for a core that never saw them
(frames-e8-gpu loses 11-14 points on this test); training on them brings
s2 and s3 back to 82-83 on test, near the reference on its own data. The
loss sits on val and ood (held-out wordings): s2 is 12 points under its
test on val, 10 on ood. Comparisons carry most of it (val comparisons
74.7, 72.5, 88.9 against 97.5-97.9).

Predictions: val 1-4 points under the reference: wrong (7-12 under). All
three pass lines 1-3 (1 in 3): no. frames-e8 checkpoints lose 3 points or
more on this test (2 in 3): right (11-14); where the new arm's gain sits
is not read yet. ood within 3 of test: right for s1 (1.4), wrong for s2
(10.4) and s3 (3.6).
Franck's (s1 weakest): on its written test (lowest val at the kept epoch)
wrong by a hair (70.8 against s2's 70.6, a tie); s1 is clearly weakest on
test (70.1 against 82-83), ood and every criterion line. s2 and s3, run
without a stop, are near the reference on test, not on val or ood.

Rule for what follows: step 5 degrades: the Read retrain uses the step-4
data (scratchpad read-step4-frames). Nothing launched; Franck decides.
