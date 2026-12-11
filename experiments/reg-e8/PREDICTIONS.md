# reg-e8: the regularisation recipe over 8 epochs (2026-12-05)

Decided by Franck 2026-12-05 (plan A/B/C in the session folder): next arm,
launched once s3-e8 is read. Written before launch.

Only change against reg-a-110: --epochs 8 (the cosine decay spans 8).
Commit 045dadc, data/evaluate (v2, seed 42), dropout 0.2, weight decay 0.1,
--overlap --keep-epochs --clip 1.0 --decay --name-runs, seeds 1, 2, 3 side
by side, 1 thread each. Seed 3 is run again (s3-e8 ran on 2 threads and was
declared outside the rule before its launch); the pair also says how far two
runs of one seed differ.

## Criteria, fixed before launch, each seed, at its kept epoch (AUC)

1. val founding comparisons > 0.9
2. test comparisons > 0.95 in every family, elevation named explicitly
3. val height comparisons >= 0.97
One seed below on one line: the arm fails the three-seed rule. No waiver
after reading. ood read once, at the kept epochs, beside test.

## Predictions (mine)

- All three seeds pass the three criteria: 1 chance in 2. The likeliest
  failure is one seed taking off late (comparisons at chance at epoch 4)
  and missing one family by a few hundredths.
- Kept epoch 7 or 8 for each seed; val accuracy 76-81 for each.
- Seed 3: within 1.5 points of s3-e8's 77.6.
- Chains still hold more than half of the missing points on every seed.
- ood within 2 points of test on every seed.

## Reading (2026-12-06 14:07-15:10; session scratchpad reg-e8/)

Runs ended 14:07 (no sleep). Kept epochs (best val accuracy): s1 8 (80.4),
s2 8 (81.0), s3 5 (72.1; its epoch 8 has 71.7).

Criteria at the kept epoch (AUC):
| seed | val founding > 0.9 | test comparisons > 0.95, every family | val height >= 0.97 |
|---|---|---|---|
| s1 (e8) | 0.998 yes | 0.994-0.999 yes (elevation 0.999) | 1.000 yes |
| s2 (e8) | 0.992 yes | 0.993-0.999 yes (elevation 0.993) | 1.000 yes |
| s3 (e5) | **0.502 no** | **no**: elevation 0.794 (others 0.984-0.991) | 0.992 yes |

By the letter the arm fails the three-seed rule, on s3 alone. No waiver.

ood (read once), balanced accuracy weighted over families, test -> ood:
s1 82.5 -> 80.6, s2 81.9 -> 79.9, s3 77.1 -> 75.1; comparisons
97.1 -> 96.7, 96.7 -> 96.8, 90.3 -> 87.9.
Carrier word (population comparisons, as written -> swapped):
s1 0.98 -> 0.22, s2 0.99 -> 0.23, s3 0.93 -> 0.46.
Chains, val AUC at the kept epoch: s1 0.69-0.79, s2 0.68-0.80, s3 0.60-0.74.
Aside: s1 val birth comparisons 0.886 (says enough 15%); test 0.994.

Predictions: all three pass (1 in 2): no, through the failure named (a late
seed). Kept epoch 7 or 8, val 76-81: right for s1 and s2, wrong for s3.
s3 within 1.5 of 77.6: wrong (72.1). ood within 2 points of test: right
(1.9-2.0).

## Diagnosis of s3 (information, after the reading)

- The recipe already has the 4000-step warmup (the code's default; in the
  checkpoint). Step 3 of the correction plan proposed what was already
  there: void.
- s3 took off at epoch 5 (s3-e8, same seed on 2 threads, at epoch 4).
- s3 at its later epochs, same three lines:
  | epoch | val founding | test comparisons | val height |
  |---|---|---|---|
  | 6 | 0.898 | 0.989-0.999 | 0.988 |
  | 7 | 0.978 | 0.993-0.999 | 0.993 |
  | 8 | 0.982 | 0.993-0.999 (elevation 0.998) | 1.000 |
  At epochs 7 and 8 s3 meets the three lines. It fails at its kept epoch
  because best val accuracy picked epoch 5 (72.1 against 71.7).
- What holds its val accuracy down at epoch 8 is one-hop on the wordings
  held out for val: 1hop:founded AUC 0.501 on val against 0.975 on test;
  1hop:population says enough 10% on val (AUC 0.858; test 0.969); 1hop:birth
  0.887 on val, 0.982 on test. Train loss 0.35, val loss 0.59.
  So: comparisons are learnt by the end; the remaining gap is reading a
  one-hop question in a wording never seen, a wording-pairing symptom.
