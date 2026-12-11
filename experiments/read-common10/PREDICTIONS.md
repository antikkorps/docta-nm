# read-common10 against read-ref10: Read on vocabulary step 1's data, 10 seeds (2026-12-09)

Franck 2026-12-09: more seeds ("oui plus de graine"), after a GPU noise of
about 4 points of median and 22 points on one seed was measured
(read-frames-full against read-full, same data, seeds and code). Replaces
the 5-seed read-common written earlier the same day (never launched).
Written before launch.

Two arms, run seed by seed in alternation (ref s1, common s1, ref s2, ...)
so both see the machine in the same state; same code (dev 1e19584, PR #147
rounded GPU widths), recipe (all the training data, --overlap, 3 epochs,
lr 1e-3, warmup 4000, dropout 0.1), seeds 1-10, GPU:
- read-ref10: data/read (the reference);
- read-common10: read-step-common (only change: the data; built with
  --evaluate step-common/evaluate; train holds the common forms, 118,411
  lines; val byte-identical to data/read, so val is the same text).

## Rule, fixed before launch

The common forms cost Read nothing if read-common10's median val exactness
is no more than 3 points under read-ref10's and it has no more seeds under
60%. Then Read trains on the vocabulary data from now on, as Evaluate does.
Otherwise Franck gets the differences.

## Also read

- The 10-seed noise: median and spread of read-ref10 against read-overlap-e3
  (5 seeds, older code), as an indication only.

## Predictions (mine)

- read-common10 within 3 points of read-ref10: 4 in 5.
- read-ref10's spread (best minus worst seed) under 15 points: 3 in 5.
- A seed's training takes 40-50 min; the 20 runs end within 17 h: 4 in 5.

## Reading (2026-12-10, 07:00)

20 runs 15:17-05:29, alternating, every one exit 0 (38-46 min each). Val
exactness at the last epoch (3), seeds 1-10:

- read-ref10:    72.1 77.3 59.0 76.7 81.8 75.9 56.2 82.6 80.4 75.1
- read-common10: 80.6 86.8 82.3 78.0 79.5 77.8 71.8 83.4 81.4 85.3

Median 81.0 against 76.3 (+4.7); range 71.8-86.8 against 56.2-82.6; seeds
under 60%: 0 against 2. Paired by seed, read-common10 is ahead in 9 of 10
(median gap +5.2; the one loss -2.3).

Rule: no more than 3 points under and no more seeds under 60%: holds, and
more. Read trains on the vocabulary data from now on, as Evaluate does.

The 10-seed noise, as an indication: read-ref10's spread 26.4 points, its
median moved from 72.1 (3 seeds) to 76.3 (10); the gap in favour of the
common forms from about 10 points (3 pairs) to 4.7 (10).

Predictions: within 3 points (4 in 5): wrong, the forms gain 4.7 instead
of costing nothing. read-ref10's spread under 15 (3 in 5): wrong, 26.4. A
run 40-50 min and the 20 within 17 h (4 in 5): right (38-46 min, 14 h 12).
