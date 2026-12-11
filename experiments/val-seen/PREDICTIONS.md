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
