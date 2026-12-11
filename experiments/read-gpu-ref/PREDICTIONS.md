# read-gpu-ref: the Read core on the GPU, current data (2026-12-08)

Written before launch. First of two arms (Franck, 2026-12-08: Read on the
GPU, never compare across two changes). Second arm: models/read-frames.

Recipe: the Read sweep's warm4000 recipe (2026-11-27): `fit_read
--max-train 40000 --epochs 2`, lr 1e-3, batch 32, warmup 4000 (default),
dropout 0.1, seeds 1-5 one after the other, `--device mps --threads 2`.
Code: dev 686df42 (PR #119 merged). Data: data/read (built 2026-12-02 from
data/, the reg-e8 data). Kept epoch: best val exactness (fit_read's rule).

Purpose: the reference the next Read arm is compared with. The sweep ran
on the CPU and on older data (before 2026-12-02), so it is an indication,
not a reference: no "same profile" rule here.

Measured before: 4,000 examples and one val pass in 49 s on the GPU.

## Predictions (mine)

- Median val exactness 55-65% (sweep warm4000 on older data: 59.1, spread
  8 points over 5 seeds): 3 in 5.
- Bridges (second hop) stay under answers on every seed: 4 in 5.
- A seed takes 5-12 min, the arm under 1 h.

## Reading (2026-12-08, 07:25; val only, no ood)

Trained 06:42-07:25 (8-9 min a seed). Kept epoch (best val exactness),
val exactness overall / answers / bridges:

| Seed | Epoch | Overall | Answers | Bridges |
|---|---|---|---|---|
| s1 | 2 | 72.7 | 72.8 | 70.9 |
| s2 | 1 | 40.1 | 37.7 | 73.4 |
| s3 | 2 | 48.9 | 47.1 | 73.3 |
| s4 | 2 | 54.2 | 52.9 | 72.0 |
| s5 | 2 | 44.8 | 43.2 | 67.6 |

Median 48.9, spread 32.5 points. Every seed sits at 38-40 on answers after
epoch 1 with bridges already near 72; only s1 takes off within the two
epochs, s3 and s4 are still climbing when the recipe stops.

Predictions: median 55-65 (3 in 5): wrong (48.9). Bridges under answers on
every seed (4 in 5): wrong, the reverse on 4 seeds of 5. Seed 5-12 min,
arm under 1 h: right.
