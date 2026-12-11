# read-overlap: the Read core with the shared-word flag (2026-12-08)

Plan approved by Franck 2026-12-08 ~11:20. Written before read-frames-full
is read and before launch.

Only change against its reference: `fit_read --overlap` (PR #121, merged by Franck
2026-12-08 ~12:50; code: dev d300858; the flag that marks excerpt words the question
also holds, PR #86 for Evaluate). Recipe: read-full's (all the training
data, 2 epochs, lr 1e-3, warmup 4000, dropout 0.1), seeds 1-5, GPU.

Reference and data, fixed now: if read-frames-full's rule is met, the
step-4 data and read-frames-full; otherwise data/read and read-full.

Why: read-full's seeds swap whole question shapes between epochs (s1 "what
elevation does X lie" 99.2 -> 21.3; s3's answers 77.2 -> 65.6). On
Evaluate the flag cured wording-template pairing (+10 points of median,
narrower spread).

## Rule, fixed before launch

The flag becomes Read's recipe if the median val exactness is at least 2
points over the reference's and no fewer seeds are over 60%. Otherwise the
recipe stays without it and Franck gets the differences.

## Predictions (mine)

- Median at least 2 points over the reference's: 3 in 5.
- Fewer seeds swap shapes (a shape over 90% at one epoch, under 30% at the
  other) than in the reference: 3 in 5.
- Spread across seeds narrower than the reference's: 3 in 5.

## Reading (2026-12-08, 16:20; val only, no ood)

read-frames-full's rule was not met, so: data/read, reference read-full.
Trained 13:15-16:20 (seeds 30-39 min, sharing the machine with the loop
measure). Kept epoch (best val exactness), overall / answers / bridges,
last epoch, read-full's same seed:

| Seed | Epoch | Overall | Answers | Bridges | Last epoch | read-full |
|---|---|---|---|---|---|---|
| s1 | 1 | 73.6 | 72.9 | 83.3 | 71.9 | 58.6 |
| s2 | 2 | 73.3 | 71.4 | 99.4 | 73.3 | 78.1 |
| s3 | 2 | 71.3 | 72.0 | 62.4 | 71.3 | 78.5 |
| s4 | 1 | 74.5 | 73.5 | 88.6 | 71.3 | 75.4 |
| s5 | 2 | 79.6 | 81.3 | 56.6 | 79.6 | 76.6 |

Median 73.6 against 76.6 (-3.0); spread 8.3 against 19.9; seeds over 60%:
5 against 4. Seeds with a shape over 90% at one epoch and under 30% at the
other: 1 (s5) against 2 (s1, s2).

Rule (median +2 points, no fewer seeds over 60%): NOT met (-3.0).
Predictions: median +2 (3 in 5): wrong. Fewer seeds swap shapes (3 in 5):
right (1 against 2). Narrower spread (3 in 5): right (8.3 against 19.9).
Bridges now vary more than answers (56.6-99.4).

Franck said before the last seed (~15:20) he prefers the narrower spread
even at a small cost; to be decided with him now, as a decision, not as
the rule met.

Decision (Franck, 2026-12-08 ~16:30): the rule is not met; Franck adopts
--overlap for its regularity (spread 8.3 against 19.9, every seed over
60%) at the cost of 3 points of median. Read's recipe from now on: all the
training data, --overlap. Next: an arm to win the 3 points back without
losing the regularity (read-overlap-e3).
