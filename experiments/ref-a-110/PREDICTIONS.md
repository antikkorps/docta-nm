# ref-a-110: predictions written before launch (2026-12-03, ~10:20)

Same data (data/evaluate, regenerated 2026-12-02 after #105 + #106), same
recipe and seeds as ref-a-106; only change: #110 (a question opening on a name
reads its first name; 11.3% of train/test questions). Seed 1 first, alone,
then seeds 2 and 3 side by side, 1 thread each. Read core kept as is
(models/core_read, 24 Nov, never saw the names-first wording), re-read on the
whole set before and after #110.

Reading rules (decided 2026-12-03): kept epoch = best val accuracy, epoch 6
always reported beside it; per-family tables across arms at a fixed epoch;
ood read once, at the end.

## Reviewer (relayed)
1. Test, names-first comparisons rejoin the other comparisons (92-98) for
   every seed. "Fairly sure."
2. Val, spread between seeds under 10 points: 1 chance in 3 (kept after the
   negative bug-coding test of 2026-12-03).

## Mine
1. Same as reviewer 1.
2. The bug-coding test was negative (founded 0.454 -> 0.458, population
   0.337 -> 0.452): seed 1 still loses transfer on founded and population
   after epoch 3 (val AUC < 0.6 at epoch 6). About 2 chances in 3.
3. Val spread under 10 points: 1 chance in 4.

## Reading (2026-12-04, 12:50; outputs in session scratchpad night/)
Kept epochs: s1 6 (70.0), s2 6 (69.4), s3 5 (66.5; epoch 6 66.3). Val spread 3.7 points.
- Prediction 1 (both): names-first test comparisons in 92-98 for every seed: **no** in absolute
  (s1 founded 0.924 / population 0.815; s2 elevation 0.798; s3 e5 birth 0.736, elevation 0.742),
  but they now track each family's other comparisons (s1 test population 0.772 overall): the
  wording no longer costs; the families themselves are weak.
- Mine 2: s1 val founded and population < 0.6 at epoch 6: **no** (population 0.479 yes, founded 0.938 no).
- Spread under 10 points (reviewer 1/3, mine 1/4): **yes**, 3.7.
- Carrier-word probe, compare population P(enough|enough) as written -> swapped:
  s1 0.67 -> 0.51, s2 0.95 -> 0.30, s3 0.92 -> 0.57 (e5 0.79 -> 0.56).
