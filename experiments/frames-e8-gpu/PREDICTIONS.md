# frames-e8-gpu: the frames-e8 arm trained again on the GPU (2026-12-06)

Decided by Franck 2026-12-06: the "no GPU" rule is lifted for training only
(branch train-device, `fit --device`). Written before frames-e8 is read.

Only change against frames-e8: --device mps (M3 GPU). Same data
(scratchpad step4-frames), same recipe and seeds; seeds one after the
other. Training code: dev at 81b9fba (PR #115 merged by Franck 2026-12-06:
dev + the device option; train/ otherwise 045dadc's). Purpose: say whether later arms may train on the GPU.
Measured before: 0.41 s a step on the GPU against 1.54 s on the CPU (40
steps): an epoch in about 15 min.

## What "same profile" means, fixed before

Two CPU runs of one seed already differ (seed 3: 77.6 and 72.1 on val), so
seeds are not compared one to one. The GPU arm stands for the CPU arm if:
1. its median val accuracy is within 3 points of the CPU arm's;
2. it has at most one seed fewer passing lines 1-3 (kept epoch);
3. no comparison family on test where the three GPU seeds all sit more
   than 0.05 AUC under the three CPU seeds;
4. the carrier word is read by as many seeds, give or take one.
If so, later arms train on the GPU and the GPU arm becomes the reference
they are compared with (never a CPU arm against a GPU arm afterwards).
Otherwise nothing moves to the GPU and Franck gets the differences.

## Predictions (mine)

- Stands for the CPU arm on the four lines: 4 chances in 5.
- An epoch takes 14-20 min, a seed about 2 h 15, the arm under 7 h.

## Reading (2026-12-07, 18:01; no ood, as planned)

Arm trained 11:43-17:49 (6 h 06; seeds 2 h 20, 1 h 51, 1 h 55; epochs
about 14 min once the step-4 reading had freed memory). Kept epochs: s1 6,
s2 8, s3 8 (val 80.9, 82.2, 84.1).

| Line of the rule | GPU | CPU (frames-e8) | Met |
|---|---|---|---|
| 1. median val within 3 points | 82.2 | 81.2 | yes |
| 2. seeds passing lines 1-3 | 3 | 3 | yes |
| 3. no family with all 3 GPU seeds > 0.05 under CPU | weakest GPU AUC 0.994 | weakest 0.959 | yes |
| 4. carrier word read (compare population) | 0.98->0.30, 0.99->0.28, 0.99->0.30 | 3 seeds | yes |

Per seed (val founding / weakest test comparison / val height): s1 0.995 /
0.994 birth / 1.000; s2 0.999 / 0.995 birth / 1.000; s3 0.997 / 0.994
elevation / 1.000.

The GPU arm stands for the CPU arm on all four lines. Prediction (4 in 5):
right. Timing prediction (epoch 14-20 min, arm under 7 h): right.
Consequence, fixed before: later arms train on the GPU and frames-e8-gpu is
their reference. Step 5 (mentions-e8) launched on the GPU at once.
