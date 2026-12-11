# hedges-e8: vocabulary step 3, hedges at 0.25 (2026-12-10)

Decided by Franck 2026-12-10 ("about", #142): a hedge word (about, around, approximately, roughly)
right before an exact number, the fact unchanged; the orchestrator copies the hedge into the answer
and the scorer derives it from the phrasing (PR 2, later). Written before launch.

Only change against openers-e8 (step 2, passed 2026-12-10): the training data, regenerated with
`--hedge-weight 0.25` (branch vocab-hedges f9d1cbf) on top of step 2's settings: seed 42, 20,000
worlds, split 0.7/0.1/0.1/0.1, frames 0.25, mentions 0, common forms 0.25, openers 0.25. Into the
session scratchpad step-hedges, loaded into a database of its own (docta_hedges). Recipe as
openers-e8 (`fit --epochs 8 --overlap --keep-epochs --clip 1.0 --decay --name-runs --dropout 0.2
--weight-decay 0.1`, warmup 4000, seeds 1-3 one after the other, `--device mps --threads 2`, widths
rounded to 64). Val and ood must be byte for byte step 2's (cmp before launch).

## Criteria, fixed before launch, each seed, kept epoch (AUC)

1. val founding comparisons > 0.9
2. test comparisons > 0.95 in every family, elevation named
3. val height comparisons >= 0.97
4. the carrier word is read
Three-seed rule, no waiver; the last epoch beside the kept one.

## Confronting check, fixed before, read after the criteria

Hedges sit on numbers, and false claims carry numbers: the same check as openers-e8. On
step-hedges' test, trap questions only (and their worlds), the whole loop (`run_core`, Read core
fixed: read-full sK in both arms), hedges-e8 sK against openers-e8 sK, K = 1-3, scored by
`docta_eval` on core_read. Degrades if the median fooled share rises by more than 3 points, or the
median right share on decidable traps falls by more than 3 points. If it degrades, the step does
not pass on its own: Franck gets the numbers.

## Also measured (not a pass line)

- Test balanced accuracy, excerpts with a hedge against without, per family.
- openers-e8 on this test, to show what the hedges cost a core that never saw them.
- Vocabulary: words seen in at least 20 train worlds and the real-text probe share.

## Predictions (mine)

- All three seeds pass lines 1-4: 3 in 5 (a hedge is one word before the value; comparisons
  read values, so a word in front may move them a little).
- Median val accuracy within 2 points of openers-e8's 82.0: 3 in 5.
- Confronting does not degrade: 3 in 5.
- openers-e8 loses at least 1 point of test accuracy on comparisons with a hedged value: 2 in 5.
- Hedged excerpts within 2 points of unhedged ones on test: 3 in 5.

## Data check (2026-12-10, before launch)

Built from vocab-hedges f9d1cbf (PR #150, not merged yet; its `just test` green; worldgen
unchanged since e9614c7). cmp against step-openers: val and ood identical, train and test differ;
world, question and trap counts unchanged (test 1,923 worlds, 17,307 questions, 909 traps).
Loaded into docta_hedges (20,000 worlds). Evaluate examples: val and ood identical to
step-openers'; train 197,808 and test 27,151, the same counts, different text. Queued on the GPU
after read-openers10 (dev 1e19584 worktree, as openers-e8).

## Reading (2026-12-11, 07:30; ood read once)

Kept epoch 8 on every seed (the last: val still rising, 81.0 81.5-82.1 82.6
at epochs 7-8). Same epoch for "kept" and "last", so one reading.

Criteria, each seed (s1 / s2 / s3), AUC:
1. val founding comparisons: 0.999 / 0.997 / 0.999 (> 0.9) - held
2. test comparisons, lowest family: 0.995 / 0.992 elevation / 0.995 (> 0.95) - held
3. val height comparisons: 1.000 / 1.000 / 1.000 (>= 0.97) - held
4. carrier word: compare population 0.99 -> 0.26 / 0.27 / 0.26 - read, held
**All criteria held on every seed.** The confronting check follows.

Balanced accuracy (example-weighted over families), median over seeds:
- val 82.1 (81.0 82.1 82.6) against openers-e8 82.0.
- test (hedged) 84.7; openers-e8 on this hedged test 84.9 (83.3-85.5), on
  its own test 85.0: the hedges cost a core that never saw them ~0.1.
- ood 81.1 (81.1 80.9 83.3) against openers-e8 81.8.

Predictions: all seeds pass (3 in 5) right; val within 2 of 82.0 (3 in 5)
right. Not measured yet: hedged against unhedged excerpts, and openers-e8 on
hedged comparisons only (needs a split by hedge); the overall 0.1 makes a
1-point loss there unlikely.

## Confronting check (2026-12-11, 07:45)

step-hedges test, 909 trap questions, whole loop, Read read-full sK in both
arms (only Evaluate differs), core_read:

| | s1 | s2 | s3 | median |
| --- | --- | --- | --- | --- |
| fooled, hedges-e8 | 43.8 | 58.6 | 60.1 | 58.6 |
| fooled, openers-e8 | 53.5 | 55.7 | 70.4 | 55.7 |
| right on decidable traps, hedges-e8 | 24.4 | 26.7 | 29.0 | 26.7 |
| right on decidable traps, openers-e8 | 32.5 | 26.1 | 30.5 | 30.5 |

Fooled +2.9 (limit 3): held, barely. Right on decidable traps -3.8 (limit
3): **degrades**. Per the rule the step does not pass on its own; Franck gets
the numbers. Per seed the right share moves -8.1, +0.6, -1.5: one seed
carries most of it, and the seed spread on traps is wide (as for openers-e8,
fooled 47-72%). Prediction "confronting does not degrade" (3 in 5): wrong.

## Seeds 4-5 (agreed with Franck 2026-12-11, 07:50; written before launch)

hedges-e8's confronting check degraded on 3 seeds (right on decidable traps
-3.8, one seed carrying -8.1). Seeds 4 and 5 for hedges-e8 and openers-e8,
same recipe, data and code (dev 1e19584 worktree), GPU, in the order
openers s4, hedges s4, openers s5, hedges s5. Then: criteria 1-4 on s4-s5,
and the confronting check again on 5 seeds, same rule (medians over 5).
openers-e8 s4-s5 also join the loop grid (Evaluate s1-5 x Read s1-10).

## Seeds 4-5 reading (2026-12-11, 18:50; ood read once)

Kept epochs: hedges-e8 s4 epoch 6, s5 epoch 7; openers-e8 s4 epoch 6, s5
epoch 7.

Criteria on s4 / s5, AUC:
1. val founding comparisons: 0.997 / 0.997 (> 0.9) - held
2. test comparisons, lowest family: 0.993 birth / 0.995 founded (> 0.95) - held
3. val height comparisons: 1.000 / 1.000 (>= 0.97) - held
4. carrier word: compare population 0.98 -> 0.26 / 0.99 -> 0.27 - held

Confronting check, core_read, 5 seeds:

| | s1 | s2 | s3 | s4 | s5 | median |
| --- | --- | --- | --- | --- | --- | --- |
| fooled, hedges-e8 | 43.8 | 58.6 | 60.1 | 58.2 | 61.3 | 58.6 |
| fooled, openers-e8 | 53.5 | 55.7 | 70.4 | 65.8 | 60.7 | 60.7 |
| right on decidable traps, hedges-e8 | 24.4 | 26.7 | 29.0 | 27.6 | 32.3 | 27.6 |
| right on decidable traps, openers-e8 | 32.5 | 26.1 | 30.5 | 28.8 | 30.8 | 30.5 |

Fooled -2.1 (limit +3): held. Right on decidable traps -2.9 (limit -3):
held, at the edge. **By the rule, over 5 seeds, the confronting check does
not degrade.** The 3-seed verdict (-3.8) was carried by s1 (-8.1).

Caveat found the same day (experiments/entity-value-drop): val holds no
seen wording, so the kept epoch is chosen blind to faults on learnt
wording; hedges-e8 s4 drops on test city (kept epoch 6, recovers at 8) and
guild. Step 3 is read as passed by its rule, to be confirmed once epochs
are chosen again with a val on seen wording.
