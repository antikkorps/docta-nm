# read-openers10: Read on vocabulary step 2 data, 10 seeds (2026-12-10)

Agreed with Franck 2026-12-10 (~07:30). Starts only if openers-e8 passes
(a go file written after its reading). Written before launch.

Only change against read-common10: the data, read-step-openers (built with
`read_data --evaluate step-openers/evaluate`, explicit paths; val checked
identical to read-step-common's). Recipe as read-common10: `fit_read
--overlap --epochs 3`, seeds 1-10, GPU, dev 1e19584.

## Rule, fixed before launch

The openers cost Read nothing if read-openers10's median val exactness (last
epoch) is no more than 3 points under read-common10's (81.0) and it has no
more seeds under 60% (read-common10: 0). Then Read trains on step 2's data.
Otherwise Franck gets the differences.

## Predictions (mine)

- Within 3 points of read-common10: 3 in 5 (openers put number words before
  the value Read must point at; "In two old registers" holds a number).
- No seed under 60%: 3 in 5.
- Range (best minus worst) under 15 points, as read-common10's 15.0: 2 in 5.

## Reading (2026-12-11, 06:40)

val exact, last epoch, seeds 1-10:
read-openers10 78.0 73.0 81.6 72.3 85.5 87.0 82.6 76.6 74.7 81.3
read-common10  80.6 86.8 82.3 78.0 79.5 77.8 71.8 83.4 81.4 85.3

- Median 79.65 against 81.0: 1.35 under, within 3 points. Seeds under 60:
  0 against 0. **Rule held: Read trains on step 2's data.**
- Range 14.7 against 15.0. Seed pairs: 3 of 10 better with openers; the
  1.35 gap is inside the GPU noise measured on Read (~4 points median).
- Predictions: within 3 points (3 in 5) right; no seed under 60 (3 in 5)
  right; range under 15 (2 in 5) right.
