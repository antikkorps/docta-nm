# read-full: the Read core on all the training data (2026-12-08)

Decided by Franck 2026-12-08 ~07:15 (option A), written while read-gpu-ref
runs (s1-s3 seen: val exactness 72.7, 39.8, 48.9; every seed at 38-40 on
answers after epoch 1, then taking off at different times or not at all).

Only change against read-gpu-ref: no --max-train (140,102 training examples
instead of 40,000: 3.5 times the steps). Same data (data/read), epochs (2),
lr, warmup 4000, dropout 0.1, seeds 1-5, GPU, code (dev 686df42).

Hypothesis: the 40,000 cap was a CPU-time compromise; late seeds run out of
steps before they take off.

## Rule, fixed before launch

All the data become Read's recipe if read-full has at least 4 seeds of 5
over 60% val exactness and a median above read-gpu-ref's. Then the
data comparison (step-4 data against data/read) is run again with this
recipe, as two arms. Otherwise the recipe stays and Franck gets the
curves.

## Predictions (mine)

- At least 4 seeds of 5 take off (val exactness over 60%): 3 in 5.
- Median val exactness above 70%: 3 in 5.
- Bridges near 73% on every seed, as now (they are learnt by epoch 1): 4
  in 5.
- About 14 min an epoch, 30 min a seed, the arm under 2 h 45.

## Reading (2026-12-08, 10:38; val only, no ood)

Trained 08:11-10:38 (29 min a seed). Kept epoch (best val exactness), val
exactness overall / answers / bridges, last epoch and read-gpu-ref beside:

| Seed | Epoch | Overall | Answers | Bridges | Last epoch | read-gpu-ref |
|---|---|---|---|---|---|---|
| s1 | 1 | 58.6 | 59.2 | 49.7 | 58.0 | 72.7 |
| s2 | 2 | 78.1 | 77.8 | 82.6 | 78.1 | 40.1 |
| s3 | 1 | 78.5 | 77.2 | 96.7 | 67.9 | 48.9 |
| s4 | 2 | 75.4 | 74.5 | 87.0 | 75.4 | 54.2 |
| s5 | 2 | 76.6 | 75.0 | 98.7 | 76.6 | 44.8 |

Median 76.6 (read-gpu-ref 48.9), spread 19.9 (32.6), 4 seeds of 5 over
60%. Rule: met. All the data become Read's recipe; the data comparison is
run again with it, as two arms.

New: whole question shapes swap between epochs (s1: "what elevation does X
lie" 99.2 -> 21.3, "which lies higher" 96.6 -> 14.8; s3's answers 77.2 ->
65.6 while its bridges rise to 98.7). s1, the only seed that took off with
40,000 examples, is the one that falls here.

Predictions: at least 4 of 5 take off (3 in 5): right. Median above 70 (3
in 5): right (76.6). Bridges near 73 on every seed (4 in 5): wrong, they
go from 49.7 to 98.7. Time: right (29 min a seed, arm 2 h 27).
