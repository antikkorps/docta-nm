# read-frames-full: the step-4 data with the full recipe (2026-12-08)

Written ~10:39, after read-full was read and before launch (10:39). Under read-full's
rule (met): the data comparison is run again with all the data. read-full
is its first arm (data/read); this is the second.

Only change against read-full: the training data, read-step4-frames (as in
read-frames). Same recipe (all 140,102 examples, 2 epochs, lr 1e-3, warmup
4000, dropout 0.1), seeds 1-5, GPU, dev 686df42. Val is the same text as
read-full's.

## Rule, fixed before launch

The step-4 data stand for Read with this recipe if the median val exactness
is no more than 3 points under read-full's (76.6) and no fewer seeds are
over 60% (4). Then Read's data are the step-4 data for the whole-loop
measure. Otherwise Franck gets the differences.

## Predictions (mine)

- Median within 3 points of read-full's: 3 in 5.
- At least one seed swaps question shapes between its epochs (a shape over
  90% at epoch 1 under 30% at epoch 2, or the reverse): 4 in 5.
- Each seed within 5 points of the same seed in read-full: 2 in 5 (with
  2.5 times the steps, the courses diverge more than with 40,000).

## Reading (2026-12-08, ~13:15; val only, no ood)

Kept epoch (best val exactness), val exactness overall / answers / bridges,
last epoch and read-full's same seed beside:

| Seed | Epoch | Overall | Answers | Bridges | Last epoch | read-full |
|---|---|---|---|---|---|---|
| s1 | 2 | 69.5 | 69.0 | 76.6 | 69.5 | 58.6 |
| s2 | 1 | 56.2 | 53.8 | 89.2 | 54.8 | 78.1 |
| s3 | 2 | 72.8 | 71.0 | 97.8 | 72.8 | 78.5 |
| s4 | 1 | 72.3 | 71.4 | 84.9 | 64.3 | 75.4 |
| s5 | 2 | 77.4 | 76.1 | 94.2 | 77.4 | 76.6 |

Median 72.3 against 76.6 (-4.3), spread 21.1 (19.9), 4 seeds over 60% (4).
Rule: not met (median more than 3 points under). Read keeps data/read with
the full recipe; read-overlap runs on data/read against read-full. Franck
gets the difference: with this recipe, the step-4 data cost about 4 points
of median on the same val text; with 40,000 examples they cost nothing.

Predictions: median within 3 points (3 in 5): wrong (-4.3). A seed swaps
shapes between epochs (4 in 5): to be read per shape; s4 falls 72.3 -> 64.3.
Each seed within 5 points of its read-full twin (2 in 5): 2 of 5 (s4, s5);
the seeds' courses diverge, as expected.

## Correction (2026-12-09, before any other use of this arm)

The data were wrong. read-step4-frames was built (2026-12-07 21:09) without
`--evaluate`, so read_data took its default data/evaluate (the old data's)
and wrote files byte-identical to data/read (checked with cmp on the four
splits). This arm therefore trained on the very same data as its reference.
It says nothing about the step-4 data, and its rule's verdict is void.

What it does measure, by accident: how far two GPU runs of the same seeds
on the same data and code drift. Per seed and median, against its twin:
- read-frames-full against read-full: [69.5, 56.2, 72.8, 72.3, 77.4] against [58.6, 78.1, 78.5, 75.4, 76.6]; per-seed difference [10.9, -21.9, -5.7, -3.1, 0.8]; medians 72.3 against 76.6.
So, on the GPU, Read arms that differ by less than about 4 points of median, or 20 points on one seed, are within run-to-run noise.
