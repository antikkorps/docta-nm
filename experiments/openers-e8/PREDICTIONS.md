# openers-e8: vocabulary step 2, openers at 0.25 (2026-12-09)

Decided by Franck 2026-12-09 (step 2: openers D and number words that are not
values E, both kept; E read with a check that confronting sources does not
degrade; reference = step 1 retrained after the GPU width fix). Written
before launch.

Only change against common-e8-w64: the training data, regenerated with
`--opener-weight 0.25` (PR #148) on top of step 1's settings: seed 42, 20,000
worlds, split 0.7/0.1/0.1/0.1, frames 0.25, mentions 0, common forms 0.25.
Into the session scratchpad step-openers, loaded into a database of its own
(docta_openers). Recipe as common-e8-w64 (`fit --epochs 8 --overlap
--keep-epochs --clip 1.0 --decay --name-runs --dropout 0.2 --weight-decay 0.1`,
warmup 4000, seeds 1-3 one after the other, `--device mps --threads 2`,
widths rounded to 64). Val and ood are byte for byte step 1's (checked with
cmp before launch): val is the same text in both arms.
If common-e8-w64 fails its "same profile" rule, this arm waits for Franck.

## Criteria, fixed before launch, each seed, kept epoch (AUC)

1. val founding comparisons > 0.9
2. test comparisons > 0.95 in every family, elevation named
3. val height comparisons >= 0.97
4. the carrier word is read
Three-seed rule, no waiver; the last epoch beside the kept one.

## Confronting check (E), fixed before, read after the criteria

On step-openers' test, questions with a trap only (and their worlds), the
whole loop (`run_core`, Read core fixed: read-full sK, the same in both arms)
with openers-e8 sK against common-e8-w64 sK, K = 1-3, scored by `docta_eval`
(trap scores). Confronting degrades if the median share of trap questions
where the core is fooled rises by more than 3 points, or the median right
share on decidable traps falls by more than 3 points. If it degrades, the
step does not pass on its own: Franck gets the numbers.

## Also measured (not a pass line)

- Test balanced accuracy, sentences with an opener against without.
- Vocabulary: words seen in at least 20 train worlds and the real-text probe
  share (cities, languages), against step 1's 233 words, 63.5% / 52.1%.
- common-e8-w64 on this test, to show what the openers cost a core that
  never saw them.

## Predictions (mine)

- All three seeds pass lines 1-4: 3 in 5 (the openers add words to read
  past, not a new trap; but "In two old registers" puts number words where
  values sit).
- Median val accuracy within 2 points of common-e8-w64's: 3 in 5.
- Confronting does not degrade (both lines within 3 points): 3 in 5.
- common-e8-w64 loses at least 1 point of test accuracy on this test
  against its own: 3 in 5.
- Vocabulary grows by 10 to 25 words (opener words seen in many worlds):
  3 in 5; probe coverage +0.5 to 2 points: 2 in 5.

## Data check (2026-12-09, before launch)

Built from vocab-openers 720dc2e (PR #148). cmp against step-common: val and
ood identical; train and test differ. Test worlds are all identical (only the
wording moves). Train: 2 of 13,969 worlds differ (w_010112, w_010976), both
had drawn the name "Time", now excluded because "time" is an opener word (the
exclusion applies when the weight is above 0, as agreed); their names, then
facts and questions, are redrawn (6,625 trap questions against 6,626).
Loaded into docta_openers; Evaluate examples built (evaluate_data from the
same commit). Against step-common's: val and ood identical; test 27,151
examples against 27,153 and train 197,808 against 197,791 (the openers add
words to sentences, which moves search hits).
Reference confirmed: common-e8-w64 stands for common-e8 (reading 15:20).

## Reading (2026-12-10, 16:10; ood read once)

Trained on the GPU, dev 1e19584, no stop. Kept epochs s1 5, s2 7, s3 6; val accuracy 83.7, 77.8,
82.0 (common-e8-w64: 83.3, 77.5, 83.1). Median 82.0 against 83.1.

1. Val founding comparisons 0.987 / 0.998 / 0.985. Holds.
2. Weakest test comparison 0.992 / 0.993 / 0.985 (members, s3); elevation 0.995 / 0.996 / 0.992. Holds.
3. Val height comparisons 1.000 each. Holds.
4. Carrier word read by all three: compare population 0.98/0.96/0.98 -> 0.28/0.30/0.31 when
   "population" is swapped for "founding year" (n=104); 1hop population 0.85/0.83/0.91 -> 0.44/0.38/0.46. Holds.
Three seeds pass: the step passes on Evaluate.

Confronting check (core_read, the whole loop with read-full sK, 909 trap questions, 897 worlds):
fooled 47.2/65.1/68.8 (median 65.1) for common-e8-w64 against 53.4/54.2/71.6 (54.2) for openers-e8,
-10.9; right on decidable traps 24.7/33.1/28.8 (28.8) against 32.6/28.5/29.4 (29.4), +0.6. Does not
degrade. Seed spread (47 to 72) dwarfs the gap: no gain claimed. Without Read (core_chain), right on
decidable traps falls 3.2 points (37.3 -> 34.1): not the line fixed before, noted.

ood (s1, s2 complete when read): weighted balanced 82.5 / 81.8 against 81.1 / 81.1; one-hop families
level, comparisons >= 0.987, two-hop population and elevation a little higher.

Predictions: all three pass (3 in 5) right; median val within 2 points (3 in 5) right (-1.1);
confronting does not degrade (3 in 5) right. Reference-on-test and vocabulary counts to come.
Go file written: read-openers10 runs after common-e8-w64 s5.

Completed 18:10. ood, all three seeds (weighted balanced): 82.5 / 81.8 / 81.6 (median 81.8) against
81.1 / 81.1 / 83.6 (81.1). Test: 85.6 / 85.0 / 83.4 against the reference's own 85.8 / 86.2 / 84.9.
common-e8-w64 on step-openers' test: 82.7 / 83.5 / 82.1, 2.7 to 3.1 points under its own test: the
openers cost a core that never saw them about 3 points, the trained arm gets them back. Prediction
"loses at least 1 point" (3 in 5) right. Last epoch val 81.7 / 77.3 / 80.9. Vocabulary count to come.

## Seeds 4-5 (agreed with Franck 2026-12-11, 07:50; written before launch)

hedges-e8's confronting check degraded on 3 seeds (right on decidable traps
-3.8, one seed carrying -8.1). Seeds 4 and 5 for hedges-e8 and openers-e8,
same recipe, data and code (dev 1e19584 worktree), GPU, in the order
openers s4, hedges s4, openers s5, hedges s5. Then: criteria 1-4 on s4-s5,
and the confronting check again on 5 seeds, same rule (medians over 5).
openers-e8 s4-s5 also join the loop grid (Evaluate s1-5 x Read s1-10).

## Seeds 4-5 (2026-12-11, 18:50)

Kept epochs s4 6, s5 7. Carrier word, compare population: 0.95 -> 0.28 /
0.98 -> 0.31. Confronting check on 5 seeds: see
experiments/hedges-e8/PREDICTIONS.md (fooled median 60.7, right on
decidable traps 30.5). Entity-value faults: s4 guild test 79.7, ood 77.9
(too cautious), val 55.0 (too confident on held wording); s5 seat val 67.2
only (test 89.3, ood 90.5): see experiments/entity-value-drop.
