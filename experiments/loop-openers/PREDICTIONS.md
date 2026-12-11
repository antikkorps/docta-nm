# loop-openers: the whole loop with vocabulary step 2 cores (2026-12-11)

Agreed with Franck 2026-12-11 (morning plan). Written before any run.

What runs: on `ood` only (step-openers' ood.jsonl is byte for byte
step-common's, md5 3d1db15d...; test wording differs and is not the
comparison), the cores (`run_core`) for pairs K = 1-3: Evaluate openers-e8
sK (model.pt, kept epoch) with Read read-openers10 sK (model.pt). Same code
as loop-common (f01e94b, worktree ~/projects/docta-nm-loop on the Ryzen),
same database docta_vocab, same four ood world chunks, 2 torch threads per
process. Only change against loop-common: the two cores. Scored by
`docta_eval` as loop-common.

Three pairs, not five: openers-e8 has three Evaluate seeds. Compared with
loop-common's pairs 1-3 (same seeds) and with its 5-pair median (61.2).

## Rule, fixed before launch
Step 2 costs the loop nothing if core_read's median ood accuracy over the 3
pairs is no more than 3 points under loop-common's 61.2 and its wrong
abstentions no more than 3 points over 18.4. Then step 2's cores are the
loop's cores. Otherwise Franck gets the differences per primitive.

## Predictions (mine)
- Within 3 points of 61.2: 4 in 5 (Evaluate ood 81.8 against 81.1; Read
  1.35 under on val, inside GPU noise).
- Median above 61.2: 2 in 5 (ood holds no openers; the gain, if any, is
  only robustness).
- Chains still under 20%: 4 in 5 (#144).
- Wrong abstentions under 18.4: 2 in 5.

## Reading (2026-12-11, 07:25; ood read once)

core_read, median over pairs 1-3 (per pair), against loop-common:

| | loop-common (5 pairs) | loop-common pairs 1-3 | loop-openers pairs 1-3 |
| --- | --- | --- | --- |
| ood accuracy | 61.2 | 57.4 61.3 61.5 | **56.5** (56.3 56.5 62.0) |
| wrong abstentions | 18.4 | 20.4 14.9 18.4 | 18.6 (20.4 18.6 13.4) |
| citation precision | 78.3 | 78.3 77.4 78.4 | 76.4 |
| abstention F1 | 74.1 | 73.9 74.1 76.2 | 74.2 |
| chains | 18.1 | 17.3 18.1 20.1 | 16.8 |
| retrieve | 81.7 | 76.1 83.3 83.5 | **73.6** (73.6 71.2 81.6) |
| compare | 80.9 | 78.9 82.6 80.9 | 81.7 |

**Rule not held**: accuracy 4.7 points under 61.2 (limit 3); wrong abstentions
held (+0.2). Predictions: within 3 points wrong; above 61.2 right (not
above); chains under 20 right; wrong abstentions under 18.4 wrong.

Observation, not yet a cause: the loss is in retrieve, and follows Read's
seeds. read-openers10 s1-3 val exact 78.0 73.0 81.6 against read-common10's
80.6 86.8 82.3; pair 2 (Read 73.0 against 86.8) loses 4.8 points of
accuracy and 12.1 of retrieve, pair 3 (81.6 against 82.3) gains 0.5.
Read's median over 10 seeds held its rule; seeds 1-3 are its weak ones.

## Diagnosis on pair 2 (written before the runs)

Same ood chunks and code on the Ryzen:
(a) loop-common pair 2 (common-e8-w64 s2 + read-common10 s2), the Ryzen
    against the Mac's 61.3: hardware check, expected within 0.5.
(b) openers-e8 s2 + read-common10 s2: Evaluate changes alone.
(c) common-e8-w64 s2 + read-openers10 s2: Read changes alone.
Expected: (c) carries the loss (near 56.5), (b) near 61.3. If so the cause
is Read seed variance, not the openers; Franck decides what follows.

## Diagnosis result (2026-12-11, 07:35)

ood, core_read, pair 2 (E = Evaluate, R = Read):

| | accuracy | wrong abst. | retrieve | chains | compare |
| --- | --- | --- | --- | --- | --- |
| Mac common E + common R (loop-common) | 61.3 | 14.9 | 83.3 | 18.1 | 82.6 |
| (a) Ryzen, same | 61.3 | 14.9 | 83.3 | 18.1 | 82.6 |
| (b) openers E + common R | 59.4 | 18.6 | 81.5 | 15.0 | 81.8 |
| (c) common E + openers R | 58.4 | 14.9 | 73.2 | 19.8 | 82.4 |
| openers E + openers R (loop-openers) | 56.5 | 18.6 | 71.2 | 16.8 | 81.7 |

- (a) identical to the Mac, every figure: hardware is not a cause.
- My prediction was half right: Read carries the retrieve loss (-10.1;
  -2.9 accuracy), but Evaluate also costs (-1.9 accuracy, +3.7 wrong
  abstentions, chains -3.1). The two add up (-4.8).
- Both s2 cores are their arm's weak seeds (Read val 73.0, the lowest but
  one of 10; Evaluate val 77.8, the lowest of 3). One pair cannot separate
  seed luck from the openers: pairing seed K with seed K is arbitrary.

## Grid (agreed with Franck 2026-12-11, 07:40; written before launch)

Each arm: Evaluate s1-3 x Read s1-10 = 30 combinations, ood, the Ryzen,
same code (f01e94b), chunks and database as above. Step 1 arm: common-e8-w64
x read-common10; step 2 arm: openers-e8 x read-openers10. The diagonal
(K, K) for K = 1-3 is reused from loop-common (Mac) and loop-openers (Ryzen):
(a) showed the Ryzen gives the Mac's figures exactly.

Rule: step 2 costs the loop nothing if core_read's median ood accuracy over
its 30 combinations is no more than 3 points under step 1's (same grid), and
its median wrong abstentions no more than 3 points over. Then step 2's cores
are the loop's cores; otherwise Franck gets the differences per primitive
and per core (median over Read seeds for each Evaluate seed, and the reverse).

Predictions (mine):
- Rule holds: 3 in 5 (Read's 10-seed median held; the pair-2 loss sat on
  two weak seeds).
- Step 2's median within 1 point of step 1's: 2 in 5.
- Read seed explains more of the spread than Evaluate seed: 3 in 5.

## Grid reading (2026-12-11, 13:45; ood)

30 combinations per arm (Evaluate s1-3 x Read s1-10), all complete (17,946 predictions each;
the Ryzen restarted at 12:01 for a Windows update, the cut combination was rerun whole).

| core_read, ood, median [range] | step 1 | step 2 | diff |
| --- | --- | --- | --- |
| accuracy | 59.8 [53.7-62.5] | 57.7 [50.5-62.5] | -2.1 |
| wrong abstentions | 18.3 [14.9-20.5] | 18.6 [13.4-28.1] | +0.3 |
| retrieve | 83.0 [71.8-84.3] | 78.4 [69.2-82.2] | -4.6 |
| chains | 18.2 [13.4-22.9] | 18.8 [12.6-24.0] | +0.5 |
| compare | 80.6 [72.1-82.9] | 79.2 [57.0-82.4] | -1.4 |
| abstention F1 | 74.1 [73.8-76.2] | 74.2 [69.4-76.3] | +0.1 |
| citation precision | 77.7 [72.8-81.9] | 75.1 [71.3-78.1] | -2.6 |

By Evaluate seed (median over Read): step 1 57.6 61.3 60.2; step 2 55.9 57.1 58.4.
By Read seed (median over Evaluate): step 1 59.9 60.3 61.5 59.2 60.7 60.1 58.6 60.6 56.4 61.2;
step 2 57.6 56.5 60.6 51.5 55.8 61.3 55.1 59.7 56.4 59.8.

**Rule held**: accuracy 2.1 points under (limit 3), wrong abstentions +0.3 (limit 3). Step 2's
cores may be the loop's cores. But retrieve loses 4.6 points over 30 combinations, a
systematic cost the rule's overall line hides; citation precision -2.6 with it.
Predictions: rule holds (3 in 5) right; within 1 point (2 in 5) wrong; Read seed explains
more of the spread than Evaluate seed (3 in 5) right (step 2: Read-seed medians span 9.8
points, Evaluate-seed medians 2.5).
The 3-pair reading (56.5) sat on weak seeds: the grid moves it to 57.7, and step 1's 5-pair
61.2 to 59.8 on its grid.

## Cross grid, diagnosis of the retrieve cost (agreed with Franck 2026-12-11, 13:50; written before launch)

Same ood chunks, code (f01e94b), database and Ryzen. Two crossed arms, Evaluate s1-3 x Read s1-10:
(A) step 1 Evaluate (common-e8-w64) with step 2 Read (read-openers10): Read changes alone.
(B) step 2 Evaluate (openers-e8) with step 1 Read (read-common10): Evaluate changes alone.
(2,2) is reused from this morning's pair-2 diagnosis (diagC = A, diagB = B); 58 runs.

Reading: median retrieve accuracy (and accuracy, wrong abstentions, citation precision) of
A and B against step 1 (83.0) and step 2 (78.4). The core whose change alone brings retrieve
within 1 point of step 2's carries the cost; if both lose part, the two parts are reported.

Predictions (mine):
- A (Read alone) loses at least 3 of the 4.6 retrieve points: 3 in 5 (pair 2: Read alone -10.1).
- B (Evaluate alone) moves wrong abstentions more than A does: 3 in 5 (pair 2: +3.7 against 0).
- The two parts roughly add up (within 1.5 points of -4.6): 3 in 5.

## Cross grid reading (2026-12-11, 19:40; ood)

58 runs on the Ryzen, none failed; scored on the Mac (`score-cross.sh`,
core_read). Medians over Evaluate s1-3 x Read s1-10 (30 cells, (2,2) from
the pair-2 diagnosis):

| arm | retrieve | accuracy | wrong abstentions | citation precision |
| --- | --- | --- | --- | --- |
| step 1 (Evaluate 1, Read 1) | 83.0 | 59.7 | 18.3 | 77.6 |
| A: Evaluate 1, Read 2 | 77.6 | 57.9 | 18.4 | 75.1 |
| B: Evaluate 2, Read 1 | 81.3 | 59.6 | 18.6 | 77.5 |
| step 2 (Evaluate 2, Read 2) | 78.4 | 57.8 | 18.6 | 74.9 |

(Step rows recomputed on the 27 grid cells: 83.0 and 78.6; the reference
78.4 is the morning's, with the pair cells.)

**Verdict by the rule: Read carries the cost.** A (Read's change alone)
brings retrieve to 77.6, within 1 point of step 2 (78.4): -5.4 against step
1, the whole loss and more. B (Evaluate's change alone) costs 1.7, a part
reported beside it. Accuracy and citation precision follow the same split
(A at step 2's level, B at step 1's).

Predictions: A loses at least 3 of the 4.6 (3 in 5): right. B moves wrong
abstentions more than A (3 in 5): right on the letter (+0.3 against +0.1)
but both sit within noise, so no claim. The parts add up within 1.5 of
-4.6 (3 in 5): wrong (-5.4 and -1.7 overshoot; step 2's Evaluate partly
makes up for its Read).

Next (to be agreed): where read-openers10 loses retrieve on ood (sentences
with an opener against without, answer span position), before step 3's
loop grid.
