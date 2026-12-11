# read-decay: Read with the cosine decay (2026-12-08)

Asked by Franck 2026-12-08 ~16:40 ("on tente l'autre levier aussi").
Written before read-overlap-e3 is read and before launch.

Only change against its reference: `fit_read --decay` (PR read-decay; the
rate falls along a cosine to a tenth by the last step, as Evaluate's
--decay). Code: dev with that PR merged. Data: data/read, all 140,102
examples, --overlap, lr 1e-3, warmup 4000, dropout 0.1, seeds 1-5, GPU.

Reference and epochs, fixed now: if read-overlap-e3's rule is met, 3
epochs against read-overlap-e3; otherwise 2 epochs against read-overlap.

## Rule, fixed before launch

The decay becomes Read's recipe if the median val exactness is at least 1
point over the reference's, the spread is no wider than the reference's
plus 2 points, and no fewer seeds are over 60%. Otherwise no decay.

## Predictions (mine)

- Median at least 1 point over the reference's: 3 in 5 (the decay steadied
  Evaluate's late epochs; here it lowers the rate where seeds still rise).
- The kept epoch is the last one on at least 4 seeds of 5 (the decay
  should end the late swaps): 3 in 5.
- Fewer seeds swap a shape between epochs (over 90% at one, under 30% at
  another) than the reference: 2 in 5 (the reference has one at most).

## Reading (2026-12-09, 07:40; val only, no ood)

Ran 03:52-07:35 on the GPU (dev 2da5535, 3 epochs as read-overlap-e3's
rule gave). Kept epoch, overall / answers / bridges, last epoch,
read-overlap-e3's same seed:

| Seed | Epoch | Overall | Answers | Bridges | Last epoch | read-overlap-e3 |
|---|---|---|---|---|---|---|
| s1 | 3 | 76.5 | 76.4 | 78.5 | 76.5 | 79.7 |
| s2 | 2 | 68.5 | 67.3 | 84.9 | 67.1 | 71.9 |
| s3 | 3 | 86.6 | 85.7 | 99.0 | 86.6 | 77.2 |
| s4 | 1 | 73.4 | 72.2 | 91.1 | 68.6 | 72.8 |
| s5 | 3 | 77.5 | 77.4 | 78.1 | 77.5 | 83.7 |

Median 76.5 against 77.2 (-0.7); spread 18.1 against 11.8; seeds over 60%:
5 and 5. Seeds with a shape over 90% at one epoch and under 30% at another
(any two epochs): 3 against 5.

Rule (median +1, spread no wider than the reference's + 2, no fewer seeds
over 60%): NOT met (median -0.7, spread +6.3). No decay: Read's recipe
stays all the training data, --overlap, 3 epochs, no decay. s3 reaches
86.6, the best Read seed so far, but the seeds spread wider.

Predictions: median +1 (3 in 5): wrong. Kept epoch the last on 4 seeds of
5 (3 in 5): wrong (3 of 5; s4 peaks at epoch 1 and falls). Fewer seeds swap
a shape (2 in 5): right (3 against 5).
