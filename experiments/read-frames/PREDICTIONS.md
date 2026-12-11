# read-frames: the Read core on the step-4 data (2026-12-08)

Written before read-gpu-ref is launched. Decided under the rule fixed
2026-12-07 before step 5 was read: step 5 degraded (mentions-e8 failed the
three-seed rule), so Read trains on the step-4 data, not the step-5 data.

Only change against read-gpu-ref: the training data, read-step4-frames
(built 2026-12-07 with docta_train.read_data from scratchpad step4-frames:
frames at 0.25, mentions off). Same worlds and questions as data/read
(140,102 / 20,922 / 19,291 / 20,045 examples); the val and ood sources are
identical to data/ (frames are written in train and test only), so val is
the same text in both arms. Same recipe, seeds, device and code.

## Rule, fixed before launch

The step-4 data stand for Read if read-frames' median val exactness is no
more than 3 points under read-gpu-ref's and no more seeds fall under 50%.
Then the whole-loop measure uses read-frames. Otherwise Read stays on the
reference data and Franck gets the differences.

## Predictions (mine)

- Median val exactness within 3 points of read-gpu-ref: 3 in 5 (frames
  vary the train sentences; val is unchanged, so little to gain there).
- Spread across seeds within 5 points of read-gpu-ref's: 3 in 5.

## Reading (2026-12-08, 08:11; val only, no ood)

Trained 07:25-08:11. Kept epoch 2 on every seed; val exactness overall /
answers / bridges, read-gpu-ref's overall beside:

| Seed | Overall | Answers | Bridges | read-gpu-ref |
|---|---|---|---|---|
| s1 | 70.8 | 70.6 | 72.8 | 72.7 |
| s2 | 40.0 | 37.6 | 72.8 | 40.1 |
| s3 | 49.9 | 48.1 | 75.5 | 48.9 |
| s4 | 55.3 | 54.0 | 72.4 | 54.2 |
| s5 | 48.4 | 46.7 | 72.1 | 44.8 |

Median 49.9 against 48.9; spread 30.8 against 32.6; seeds under 50%: 3
against 3. Each seed follows the same course on both data (within 3.6
points): the take-off, not the data, sets the score.

Rule: met (median not under the reference's minus 3, no more seeds under
50%): the step-4 data stand for Read. Caveat: with this recipe the
comparison is dominated by take-off; read-full tests the recipe.
Predictions: median within 3 points (3 in 5): right (+1.0). Spread within
5 points (3 in 5): right (1.8 narrower).

## Correction (2026-12-09, before any other use of this arm)

The data were wrong. read-step4-frames was built (2026-12-07 21:09) without
`--evaluate`, so read_data took its default data/evaluate (the old data's)
and wrote files byte-identical to data/read (checked with cmp on the four
splits). This arm therefore trained on the very same data as its reference.
It says nothing about the step-4 data, and its rule's verdict is void.

What it does measure, by accident: how far two GPU runs of the same seeds
on the same data and code drift. Per seed and median, against its twin:
- read-frames against read-gpu-ref: [70.8, 40.0, 49.9, 55.3, 48.4] against [72.7, 40.1, 48.9, 54.2, 44.8]; per-seed difference [-1.9, -0.1, 1.0, 1.1, 3.6]; medians 49.9 against 48.9.
So, on the GPU, Read arms that differ by less than about 4 points of median, or 20 points on one seed, are within run-to-run noise.
