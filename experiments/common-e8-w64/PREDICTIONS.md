# common-e8-w64: step 1 retrained with GPU batch widths rounded (2026-12-09)

Decided with Franck 2026-12-09: the first GPU arm after PR #147 (batch
widths rounded to 64 on a GPU) retrains common-e8 as the reference step 2
is compared with. Written before launch.

Only change against common-e8: the training code, dev 1e19584 (PR #147: GPU
batches padded to a multiple of 64; dropout draws over wider tensors). Same
data (scratchpad step-common/evaluate), recipe, seeds 1-3 one after the
other, GPU.

## "Same profile" rule, fixed before (as frames-e8-gpu's)

common-e8-w64 stands for common-e8 if:
1. its median val accuracy is within 3 points of common-e8's (82.2);
2. it has at most one seed fewer passing lines 1-3 (common-e8: 3);
3. no comparison family on test where all three new seeds sit more than
   0.05 AUC under all three common-e8 seeds;
4. the carrier word is read by as many seeds, give or take one.
If so, it becomes step 2's reference. Otherwise Franck gets the differences.

## Predictions (mine)

- Stands for common-e8 on the four lines: 4 in 5.
- Epochs no slower than common-e8's 12-13 min (the memory no longer grows):
  3 in 5; GPU memory flat near 3-4 GB for the training process: 4 in 5.

## Reading (2026-12-09, 15:20; ood read once)

Trained 2026-12-09 on the GPU, dev 1e19584, no stop. Kept epochs s1 8, s2 6,
s3 6; val accuracy 83.3, 77.5, 83.1 (common-e8: 83.0, 82.2, 81.5).

1. Median val 83.1 against 82.2: within 3 points. Holds.
2. Lines 1-3, all three seeds pass (val founding 0.994/0.992/0.994; weakest
   test comparison 0.994/0.995/0.995; val height 1.000 each), as common-e8.
   Holds.
3. No test family where all three new seeds sit 0.05 under all three
   common-e8 seeds (closest: 2hop:members 0.892/0.892/0.795 against
   0.765/0.885/0.868). Holds.
4. Carrier word read by all three (compare population 0.99/0.98/0.97 ->
   0.25/0.28/0.25), as common-e8. Holds.

common-e8-w64 stands for common-e8: step 2's reference.

Weak spot, not a pass line: s2 on val only (the step 4 text, no common
forms): 1hop:population AUC 0.452, 1hop:seat says enough 6.5%, 2hop:founded
0.450, while its test and ood 1-hop families sit at 0.96-0.99. common-e8's
s2 had the same val population dip (0.672). Read as a seed that leans on the
common forms' wording; to watch in openers-e8.

Predictions: stands for common-e8 (4 in 5): right. Epochs no slower than
12-13 min (3 in 5): wrong, about 14 min (s2 10:55-12:48, with CPU jobs
beside it). GPU memory flat near 3-4 GB (4 in 5): wrong on the level, right
on flat: about 8.7 GB, flat.

## Seeds 4 and 5 (added 2026-12-10)

Trained after openers-e8, same code, data and recipe, only so the whole loop
(loop-common) has five clean core pairs. Not part of the verdict above.
