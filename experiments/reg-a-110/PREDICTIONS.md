# reg-a-110: regularisation arm, written before launch (2026-12-03, ~12:10)

Seed 1, same data (data/evaluate), recipe and thread count (1) as ref-a-110
s1, code dev 045dadc (#110 + #111); only change: --dropout 0.2
--weight-decay 0.1 (was 0.1 and AdamW's 0.01). Runs beside ref-a-110 s2/s3.

## Criteria (seed 1, epoch 6), fixed before launch
- val comparison founding AUC > 0.9
- test unchanged (comparisons AUC > 0.95)
- val height no longer erodes (epoch 6 AUC not below its epoch-4 value)
First cell to read: carrier-word probe on population comparisons; if seed 1
regularised drops like seed 2 (0.98 -> 0.22), the arm acted on the mechanism,
whatever the overall score.

## Reviewer (relayed)
1 chance in 3 (kept; leaning lower after the lookalike count: nothing in the
data makes the carrier word worth reading).

## Mine
1 chance in 4 for the three criteria together; the height criterion alone
1 chance in 2 (it is the erosion symptom regularisation aims at).

## Reading (2026-12-04, 12:50; outputs in session scratchpad night/)
Epoch 6 kept (val 77.8, val loss 0.431, still falling).
- Carrier-word probe, compare population: 0.99 -> 0.26 (1-hop 0.87 -> 0.43): reads the word, as ref-a-106 s2.
- Val comparison founding AUC 0.996 > 0.9: **yes**.
- Test comparisons AUC > 0.95: **yes** (0.991-0.999, every family).
- Val height not below epoch 4: **no by the letter**, 0.993 at epoch 4 -> 0.978 at epoch 6
  (the erosion the criterion targeted was 0.91 -> 0.77). Two criteria of three; the threshold is not moved.
- Rewrite (val excerpts as written vs seen clause): birth 0.992/0.989, founded 0.996/0.995,
  population 0.994/0.990: the held-out clauses read as well as seen ones.
- Four cells: every comparison family 0.978-0.999 in all four. One seed only.
- Franck (2026-12-04, ~13:00): height 0.993 -> 0.978 is not the erosion targeted (0.91 -> 0.77): two criteria of three by the letter, the third waived by Franck.
  Seeds 2 and 3 launched after the Mac reboot; step 4 decided after they read, with the range probe and draw 43.

## Seeds 2 and 3: rules fixed before any reading (Franck, 2026-12-04, before 13:57)

- Height: val height AUC >= 0.97 at the epoch kept, for each seed, with no
  relative condition beside it. Seed 1 (0.978) passes it; the threshold was
  not cut at its value.
- What a failure means: one seed under 0.97 and the arm does not pass the
  three-seed rule by the letter, written as such. No second waiver after
  reading.
- Trajectory, for information only: height AUC at epochs 4, 5, 6 for each
  seed, no criterion. Falling on all three seeds while the loss falls is a
  signal for more epochs, even if the threshold holds.
- Two readings added, predictions below written before them:
  1. Accuracy per family at the threshold used, not only AUCs: where the 22
     missing points sit (outside comparisons, or in the decision threshold).
  2. ood beside test: the figure that weighs on step 4.

### Predictions (mine, before reading)
- Height >= 0.97 on both seeds 2 and 3: 2 chances in 3 (seed 1 at 0.978 has
  little margin; seed spread on ref-a-110 was 3.7 points of val accuracy).
- Missing points: mostly outside comparisons. Comparisons >= 0.90 accuracy
  per family; 2-hop number questions (city/guild through a link) 0.55-0.70;
  1-hop link questions (home, guild, seat) 0.70-0.85. At least 2/3 of the
  missing points in 2-hop and link families on each seed.
- ood vs test (accuracy, epoch kept): ood 8-15 points under test; comparisons
  hold better on ood (drop under 5 points) than chains.

### Fable (relayed, before reading)
- Agrees on the 22 points (mostly chains and link questions).
- ood: more pessimistic on comparisons than "under 5 points": the carrier
  word was learnt on seen wordings, and ood's wordings are held out on
  purpose. (No number given; read as: comparison drop on ood of 5 points or
  more.) Chance given by Fable: 6 in 10 (regularisation may have learnt to
  read the word rather than the clause).

## s3-e8: seed 3 again over 8 epochs (Franck, 2026-12-04 ~21:30), written before launch

Same commit 045dadc, data and flags as s3, --epochs 8 (the cosine decay now
spans 8 epochs, so it is not the same recipe: outside the three-seed rule,
information only). Launched when s2/s3 end (~00:40), 3 threads.
Question: at epoch 4, s3 had not taken off (val 0.622, "who is taller?"
0.511 at threshold, like ref-a-110 s3 which took off late and ended last).
Under-training: height AUC rises past 0.97 with the extra epochs and stays.
Erosion: height rises then falls while the loss keeps falling.
- Mine: s3-e8 takes off by epoch 6; best val epoch 7 or 8, val 0.74-0.80;
  height AUC >= 0.97 at its kept epoch, 3 chances in 5; height falling over
  its last three epochs while val loss falls, 1 chance in 4.

## Reading, seeds 2 and 3 (2026-12-05 10:20-10:51; session scratchpad night2/)

Runs ended 10:20 (Mac idle-slept 22:00-07:03: paused, not killed). Kept
epoch: 6 for both (best val). Val accuracy: s1 77.8, s2 79.2, s3 67.0.

Criteria, by the letter (AUC):
| seed | val founding > 0.9 | test comparisons > 0.95, every family | val height >= 0.97 |
|---|---|---|---|
| s1 | 0.996 yes | 0.991-0.999 yes | 0.978 yes |
| s2 | 0.913 yes | **no**: elevation 0.865 (others 0.993-0.998) | 1.000 yes |
| s3 | **0.704 no** | **no**: elevation 0.932 (others 0.967-0.987) | 0.980 yes |
The arm does not pass the three-seed rule by the letter: it fails on test
elevation (s2, s3) and val founding (s3), not on height.
Height trajectory (info): s2 1.000 / 1.000 / 1.000; s3 0.481 / 0.597 / 0.980
(learnt late, between epochs 5 and 6; no erosion on either seed).

Missing points by group (balanced val, epoch 6): s2 2-hop 71%, links 8%,
1-hop numbers 10%, comparisons 11%; s3 53 / 9 / 19 / 19.
- "At least 2/3 in 2-hop and link families": s2 yes (79%), s3 no (62%).
- "Comparisons >= 0.90 per family": no (s2 val elevation 0.53, founded 0.86).
- "2-hop 0.55-0.70": yes (s2 0.60-0.67, s3 0.54-0.59).
- "Links 0.70-0.85": s2 guild 0.82, seat 0.85: yes.
- Height on both seeds, 2 in 3: happened.

ood beside test (balanced accuracy, families with n >= 50, read once):
| seed | all test / ood | comparisons test / ood | 2-hop test / ood |
|---|---|---|---|
| s1 | 80.7 / 79.3 | 95.7 / 94.7 | 65.4 / 61.8 |
| s2 | 79.9 / 79.0 | 93.9 / 93.8 | 63.5 / 61.4 |
| s3 | 70.7 / 70.2 | 92.4 / 90.3 | 57.1 / 57.9 |
- Mine, "ood 8-15 points under test": **no**, 0.5-1.4 points.
- Mine, "comparisons drop under 5 points on ood": **yes** (0.1-2.1). Fable's
  "5 points or more" (6 in 10): no. Largest family drop: s3 elevation 9.9.
- Ood comparison AUC: s1 0.979-0.994, s2 0.871 (elevation) / 0.995-0.996,
  s3 0.921 (elevation) / 0.957-0.980.

Carrier-word probe (test, compare population, as written -> swapped):
s2 0.98 -> 0.22, s3 0.88 -> 0.32 (s1 0.99 -> 0.26): all three seeds read
the word.

Elevation is the family that fails on s2 and s3, on val (s2 0.688), test and
ood alike, while s1 holds it (test 0.995, ood 0.993).

## Elevation diagnosis (2026-12-05 ~11:30; night2/unit_word.out, elevation_*.out)

- Unit probe (metres <-> centimetres, "enough" examples, test): every seed
  reads the unit on 1-hop elevation (s2 0.90 -> 0.04); s2 reads it on height
  comparisons (0.96 -> 0.07), s1 hardly (0.95 -> 0.90). Not a unit-blind core.
- s2's elevation comparisons are blurred uniformly, not on one wording:
  "enough" 0.60-0.84 for every elevation clause and 0.69-0.71 for every
  question template; "not enough" 0.29-0.31 for every template, and 0.39
  even when the entity lacking an elevation has no sentence at all (s1:
  0.93-0.95 vs 0.03-0.05). No lookalike, clause or question wording singles
  itself out.
- Val elevation comparison AUC for s2 was still rising: 0.531 / 0.673 /
  0.688 (epochs 4-6); s3 learnt comparisons only between epochs 5 and 6.
Hypothesis (to test, not concluded): families that take off late are not
finished at 6 epochs with the cosine ending; under-training per family,
not a data shortcut. s3-e8 is the first test.

## Reading, s3-e8 (2026-12-05 ~16:45; session scratchpad s3e8/)

Run ended ~16:40. Kept epoch 7 (val accuracy 77.6; epoch 8 ties at 77.6
with a higher val loss, 0.470 against 0.435; train loss 0.34 then 0.30).
Val accuracy per epoch: 50.0 / 63.0 / 63.1 / 70.6 / 72.6 / 75.6 / 77.6 / 77.6.

Criteria at the kept epoch (AUC), information only, outside the three-seed rule:
- val founding comparisons 0.952 (> 0.9): yes. s3 over 6 epochs: 0.704.
- test comparisons, every family > 0.95: yes, 0.992-0.999 (elevation 0.999;
  s3 over 6 epochs: 0.932).
- val height comparisons 1.000 at epochs 6, 7 and 8 (>= 0.97): yes.

Predictions: took off by epoch 6: right (comparisons moved at epochs 4-5).
Best epoch 7 or 8, val 0.74-0.80: right. Height >= 0.97: right. Erosion
signature: absent (height flat at 1.000 while val loss fell then rose).

H1 (under-training): holds on this seed. Limits, to keep beside it:
- one seed; the cosine over 8 epochs also keeps the rate higher for longer,
  so at its own epoch 6 this run already passed (elevation 0.981, founding
  0.965): the gain is not only "two more epochs";
- founding did not rise after epoch 6 (0.965 / 0.952 / 0.960), it was
  already past the bar: the plan's wording "rising after epoch 6" holds
  for elevation (0.981 -> 0.995) only;
- val loss rises at epoch 8 while train loss falls: nothing points to
  training longer than 8.
Chains unchanged: val 2-hop AUC 0.61-0.79 at the kept epoch.
