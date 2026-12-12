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
