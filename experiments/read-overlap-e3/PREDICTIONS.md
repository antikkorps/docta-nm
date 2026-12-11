# read-overlap-e3: Read with --overlap, three epochs (2026-12-08)

Asked by Franck 2026-12-08 ~16:30: win back the 3 points of median
--overlap cost, and consolidate. Written before launch.

Only change against read-overlap: --epochs 3 instead of 2. Same data
(data/read, all 140,102 examples), --overlap, lr 1e-3, warmup 4000,
dropout 0.1, seeds 1-5, GPU, code dev d300858. Kept epoch: best val
exactness (fit_read's rule), so a third epoch can only add a candidate.

Why this first: three of read-overlap's seeds peak at their last epoch
(s2 73.3, s3 71.3, s5 79.6), still rising; no code change is needed. A
learning-rate decay (Evaluate's --decay, which steadied its late epochs) is
the other lever; fit_read has none yet: a PR, then its own arm.

## Rule, fixed before launch

Three epochs become Read's recipe if the median val exactness is at least
2 points over read-overlap's (73.6), the spread is no wider than 12 points,
and all five seeds stay over 60%. Otherwise two epochs stay.

## Predictions (mine)

- Median at least 75.6: 2 in 5 (the seeds that peaked at epoch 1 gain
  nothing; the rising ones may gain 1-3 points).
- Spread no wider than 12 points: 4 in 5.
- At least one seed's best epoch is the third: 4 in 5.
- About 45-55 min a seed while the loop measure shares the machine; the arm
  near 4 h 30.

## Reading (2026-12-08, 21:10; val only, no ood)

Trained 16:27-21:07 (about 55 min a seed, sharing the machine). Kept epoch,
overall / answers / bridges, last epoch, read-overlap's same seed:

| Seed | Epoch | Overall | Answers | Bridges | Last epoch | read-overlap |
|---|---|---|---|---|---|---|
| s1 | 3 | 79.7 | 78.3 | 98.3 | 79.7 | 73.6 |
| s2 | 3 | 71.9 | 70.7 | 87.3 | 71.9 | 73.3 |
| s3 | 2 | 77.2 | 76.5 | 87.4 | 75.6 | 71.3 |
| s4 | 3 | 72.8 | 71.1 | 95.5 | 72.8 | 74.5 |
| s5 | 3 | 83.7 | 82.9 | 94.4 | 83.7 | 79.6 |

Median 77.2 against 73.6 (+3.6); spread 11.8 (8.3); lowest seed 71.9.
Bridges 87.3-98.3 on every seed (read-overlap: 56.6-99.4).

Rule (median >= 75.6, spread <= 12, all over 60%): MET. Three epochs
become Read's recipe: all the training data, --overlap, 3 epochs. The 3
points --overlap cost are won back (77.2 against read-full's 76.6), with a
spread of 11.8 against read-full's 19.9.

Predictions: median >= 75.6 (2 in 5): right. Spread <= 12 (4 in 5): right,
by a hair. A seed's best epoch is the third (4 in 5): right (4 seeds).
Time: right (about 55 min a seed). read-decay runs with 3 epochs against
this arm (its rule, fixed before).
