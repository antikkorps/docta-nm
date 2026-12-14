# joined-cf: counterfactual pairs on step 4 data (2026-12-12, written before the run)

## Why

experiments/counterfactual-pairs closes the elimination shortcut on
step-hedges data (exploratory look, s1-s4 at kept epochs, before its
reading: swap probe 1-2 % on city, guild, seat; elimination check flat;
val above hedges-e8; truncation cue ruled out). joined-e8 (vocabulary step
4) has the same shortcut (experiments/subject-binding follow-up: s1 city
17 -> 74, guild 18 -> 63, seat 17 -> 63) and is the data the next steps
build on, so it needs the pairs too. Launched before counterfactual-pairs
is read so the Mac does not stand idle overnight; if that reading fails,
this run is read as a diagnostic only and nothing is built on it.

## What changes

Arm **joined-cf**: step-joined data (vocabulary step 4, joined 0.25) plus
pairs from `python -m docta_train.counterfactual` (dev a7a8747, PR #168),
share 0.5, seed 0. Joined sentences lose only the asked clause. Built:
26,155 copies (34 % of 76,249 "enough" examples; the rest blocked as in
hedges-cf); balanced train 184,088, 23,679 copies kept; val byte-identical
to step-joined's. Changed excerpts open on their title's subject as often
as natural sources do (same check, 87.5 % both; the check misses titles
"Notes on X", so it is equal, not 100 %).
Recipe of joined-e8 otherwise (8 epochs, same flags, mps, one seed at a
time), seeds 1-3 as joined-e8; epoch kept by the val-seen rule on
seen-joined.

## Reading rule, fixed before

Reference: joined-e8 s1-3 at their val-seen epochs (8, 8, 8).
Same three criteria as counterfactual-pairs, on seen-joined:
1. elimination check, city/guild/seat: median 30 or less, no seed above 40;
2. swap probe, city/guild/seat: median 20 or less, no seed above 30;
3. no cost: val median no more than 1 point under joined-e8's; numeric
   1-hop families still bind (10 or less, median); no seed under the seen
   floor (85) on any 1-hop or compare family (joined-e8: s1 and s3 flagged).
Plus the truncation-cue check of counterfactual-pairs (same rule, joined-e8
as baseline).
All pass: joined-cf becomes the Evaluate base for step 3 (confront) and
the next vocabulary step.

## Predictions (odds)

- criterion 1: 85 %
- criterion 2: 80 %
- criterion 3: 70 % (two joined-e8 seeds were under the floor; pairs lifted
  hedges' floor, but joined is harder)
- truncation cue ruled out: 80 %

Script: session folder run-joined-cf.sh, worktree docta-nm-jcf (a7a8747,
commit-checked), output models/joined-cf/sK. Starts when hedges-cf s5 ends.

## Reading (2026-12-13, 07:17)

Kept epochs (val-seen rule): s1 8, s2 7, s3 7. Outputs: session scratchpad
subject-binding/*joined-cf*, truncation-cue-joined.out, val-seen-jcf/.
The truncation script failed on joined sources overnight ("joined": null in
phrasings); fixed (null read as no join, hedges results unchanged) and
rerun on joined-cf and joined-e8 this morning.

| | s1 | s2 | s3 | median | joined-e8 median |
| --- | --- | --- | --- | --- | --- |
| 1. elimination, city | 19.0 | 18.4 | 19.9 | 19.0 | 50.0 |
| 1. elimination, guild | 15.3 | 17.3 | 17.7 | 17.3 | 65.0 |
| 1. elimination, seat | 16.1 | 10.7 | 16.7 | 16.1 | 25.0 |
| 2. swap, city | 8.7 | 7.4 | 8.7 | 8.7 | 28.6 |
| 2. swap, guild | 3.5 | 3.5 | 5.2 | 3.5 | 41.0 |
| 2. swap, seat | 7.1 | 4.9 | 8.8 | 7.1 | 23.4 |
| val at kept epoch | 83.8 | 84.2 | 83.3 | 83.8 | 81.1 |
| swap, numeric families (median) | 10.3 | 7.7 | 10.4 | 10.3 | 10.5 |

1. Held (max 19.9, limits 30 / 40).
2. Held (max 8.8, limits 20 / 30).
3. val +2.7; seen floor held on every 1-hop and compare family of every
   seed (joined-e8: s1 and s3 flagged). Numeric binding: the rule says
   "10 or less, median" without saying which median. Pooled over seeds and
   families: 9.4, held; median of the per-seed medians: 10.3, just over;
   per family over seeds, founded 11.6 and members 10.3 are over. joined-e8
   itself sits at 10.5, so this is not a cost of the pairs, but under the
   strict reading criterion 3 is not met. Not settled here: Franck's call.
Truncation cue: largest drop 1.8 (joined-e8 2.9), medians within 0.5.
Ruled out.
Predictions: criterion 1 (85 %) right; criterion 2 (80 %) right;
criterion 3 (70 %) open on the numeric reading; truncation (80 %) right.

## Decision (2026-12-13, Franck): criterion 3, strict reading

Criterion 3 is not met under the strict reading (median of the per-seed
medians, 10.3 > 10). The pooled reading (9.4) is not adopted after the
fact. joined-cf stays the base: its numeric binding does not regress
against joined-e8 (10.5), the miss is a ceiling not reached, and criteria
1-2 hold by a wide margin (swap divided by 5 to 10). Numeric binding is
reported beside the criteria in later arms (joined-pairs), not turned into
a criterion after the fact. From now on, a limit on a median says which
median (per seed, then over seeds; or pooled).
