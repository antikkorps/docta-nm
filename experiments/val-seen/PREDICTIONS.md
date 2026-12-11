# A val on seen wording, and epochs chosen again (2026-12-11, written before the run)

Agreed with Franck 2026-12-11, 20:30, after experiments/entity-value-drop:
val holds held wording only, so the kept epoch is chosen blind to faults
on learnt wording.

## The data

The generator draws each world's split from its own seed, and adding
worlds never moves the existing ones (worldgen/tests/determinism.rs). With
`--worlds 22000` instead of 20000 and every other option unchanged, worlds
w_000000-w_019999 come out as before, and the train-split worlds among
w_020000-w_021999 (about 1,400) are **seen-wording worlds no core has
read**: `seen.jsonl`. No generator, schema or `fit` change.

Built for two steps, each with its own settings (vocab-hedges f9d1cbf):
- step-openers' settings: `seen-openers`;
- step-hedges' settings (`--hedge-weight 0.25`): `seen-hedges`.
Checks before use: the first 20,000 worlds' records identical to the
step's own files (train, val, test, ood); the new worlds loaded alone in
their own database; Evaluate examples built as for the step.

## What runs

Every saved epoch (1-8) of hedges-e8 and openers-e8, seeds 1-5, scored on
its step's seen set, balanced as `fit` balances val (the run's seed).
Per epoch: seen accuracy, and per family (scratchpad/family.py) balanced
accuracy. val accuracy is the one each run logged.

## The rule, fixed before

- **Kept epoch: the best mean of val accuracy and seen accuracy.**
- **Floor:** on the kept epoch, every one-hop and compare family on seen at
  85 or above; a seed below is flagged and reported, not hidden in a
  median. Two-hop families are reported only (known weak, 60-75).
- Step 3 (hedges-e8 against openers-e8) is read again on the epochs so
  chosen: criteria 1-4 and the confronting check, same rules, 5 seeds.

## Predictions (odds)

- hedges-e8 s4 is moved off epoch 6 (to 7 or 8): 70 %.
- At least one seed per arm is flagged on guild even on its newly kept
  epoch (a seed fault, not a selection one): 60 %.
- Step 3's confronting verdict does not change (still within limits): 65 %.
- Seen accuracy runs above val accuracy on every kept epoch (seen wording
  is easier): 85 %.

## Reading (2026-12-11, 22:45)

Data: seen-openers and seen-hedges, 1,382 new train-split worlds each,
19,587 Evaluate examples; for both steps the first 20,000 worlds came out
identical to the step's own train, val, test and ood files. Sweep on the
Ryzen (`scratchpad/score_seen.py`, three runs killed by OOM at ten in
parallel and rerun alone), rule applied by `scratchpad/reselect.py`
(output `scratchpad/val-seen-reselect.out`).

| run | kept epoch | val | seen | floor (1-hop, compare >= 85 on seen) |
| --- | --- | --- | --- | --- |
| hedges-e8 s1 | 8 -> 8 | 81.0 | 86.5 | held |
| hedges-e8 s2 | 8 -> 8 | 82.1 | 84.7 | flagged: guild 84.7 |
| hedges-e8 s3 | 8 -> 8 | 82.6 | 85.5 | held |
| hedges-e8 s4 | **6 -> 8** | 80.9 | 85.6 | flagged: seat 83.9 |
| hedges-e8 s5 | 7 -> 7 | 81.4 | 84.2 | flagged: seat 83.9 |
| openers-e8 s1 | **5 -> 7** | 83.1 | 87.4 | held |
| openers-e8 s2 | 7 -> 7 | 77.8 | 85.4 | held |
| openers-e8 s3 | **6 -> 7** | 81.6 | 84.9 | held |
| openers-e8 s4 | 6 -> 6 | 78.3 | 83.2 | held (guild 85.0) |
| openers-e8 s5 | 7 -> 7 | 81.3 | 85.6 | held |

hedges-e8 s4 on seen: city 79.6 at epoch 6, 86.7 at epoch 8: the
selection fault of experiments/entity-value-drop, caught.

**Flags: hedges-e8 3 seeds of 5, openers-e8 none.** Every flag sits on an
entity-valued family (guild, seat) and holds at every epoch of its seed: a
seed fault no epoch choice repairs. On seen wording, hedges-e8 learns
entity values less reliably than openers-e8: a cost of step 3 the old rule
could not see.

Predictions: hedges-e8 s4 moved (70 %): right. A seed flagged on guild in
each arm (60 %): wrong (openers none; hedges' flags are mostly seat).
Seen above val on every kept epoch (85 %): right. Confronting verdict
unchanged (65 %): pending, the three moved epochs rerun.

Limit: 1,382 worlds give a noisier family score than test (openers-e8 s4
guild 85.0 on seen, 79.7 on test). A larger seen set (4,000 worlds) would
tighten it.

### Correction (2026-12-11, 23:00)

The reading above says hedges-e8 "learns entity values less reliably" from
3 flags against 0. That overstates it. Medians over 5 seeds on seen, kept
epochs, hedges-e8 against openers-e8: guild 88.8 / 88.9, seat 90.3 / 90.3,
city 89.6 / 90.1. The flags sit within a point of the floor (84.7, 83.9,
83.9 against openers-e8 s4's 85.0), inside the seen set's noise. And hedges
never touch an entity value: worldgen/src/hedges.rs sets them before
numbers only. What holds is a spread of entity-valued families across
seeds in **both** arms (guild 84.7-91.3), not a cost of step 3. The floor
flags seeds; it does not compare arms. Step 3's cost on entity values is
not shown.

### Confronting check on the epochs chosen again (2026-12-11, 23:10)

Rerun for the three moved epochs only (`confront-reselected.sh`; same
traps, Read read-full sK, code and database): hedges-e8 s4 epoch 8 fooled
48.8, right 22.6; openers-e8 s1 epoch 7 fooled 56.0, right 35.1; openers-e8
s3 epoch 7 fooled 63.5, right 29.6. Medians over 5:

| | hedges-e8 | openers-e8 | change | limit |
| --- | --- | --- | --- | --- |
| fooled | 58.6 | 60.7 | -2.1 | +3 |
| right on decidable traps | 26.7 | 29.6 | -2.9 | -3 |

Within limits, as before, and still at the edge on the right share.
Prediction "verdict unchanged" (65 %): right. Step 3 stays on hold, by
Franck's choice, until the entity-value spread is understood (subject
binding test, experiments/subject-binding).
