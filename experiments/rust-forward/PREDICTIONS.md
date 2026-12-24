# The Evaluate core's forward pass in Rust

## Why

Roadmap item 11: what ships to a user is one small binary, with no Python
and no PyTorch (about 600 MB today for 5 MB of cores). The loop is not
stable enough to port yet. The forward pass of a core does not depend on
that: it is a few fixed operations, and it is the part that must never
drift from training. This step writes it and measures it; nothing in the
Python loop changes.

## What is written

- A crate `engine/` (`docta-engine`) in the workspace, with no dependency
  beyond `serde_json`: the forward pass of `CoreEvaluate` (`model.py`) from
  token ids to the logit of "this is enough", in plain `f32` code we own.
  Embeddings of tokens, positions and the overlap flag; the sentence mask
  of the local heads; pre-norm layers (attention, ReLU feed-forward); the
  last norm; the head.
- `python -m docta_train.export_core CHECKPOINT OUT`: a core's weights in a
  format of ours (one line of JSON naming each tensor with its shape, then
  the `f32` values, little-endian). PyTorch's own file is a pickle; reading
  it in Rust would bring a dependency for nothing.
- Token ids still come from Python here: the tokens (`words.py`) are the
  next step, with their own equality test.

## Measure

On the Ryzen, the five Evaluate cores of the reference tour (`forms-1`),
2,000 examples of `val` each, drawn by a fixed seed: the ids Python gives
the core and the logit PyTorch returns, written to a file; the Rust binary
reads the ids and returns its logits.

- Equality: the largest absolute difference of logits, and the number of
  examples whose decision (logit against the core's threshold) differs.
- Cost, one core, one thread, the same 2,000 examples one by one: time per
  example for PyTorch and for the binary; the binary's size; its peak
  memory; time from start to a first answer, against Python importing
  PyTorch and loading the core.

Calibration before reading: the comparison must move when it should. One
weight of one layer changed by 0.01, and the local heads read as global:
each must show as a difference above the bound of the rule.

## Rule

The step holds if, for each of the five cores, the largest difference of
logits is at most 1e-3 and no decision differs. Cost figures are reported
as they are; if the binary takes more than ten times PyTorch's time per
example, that is treated before the tokens are ported. `test` and `ood`
are not read.

## Predictions (odds)

1. Largest difference at most 1e-4 on every core. 75 %
2. No decision differs on any core. 85 %
3. The rule holds. 80 %
4. Binary of 1 MB at most (release, stripped). 75 %
5. Peak memory of 30 MB at most. 70 %
6. Time per example at most ten times PyTorch's on one thread. 60 %:
   plain loops against a tuned library.
7. Start to first answer in 50 ms at most; Python with PyTorch takes more
   than 1 s. 80 %

## Calibration (2026-12-24, on the Mac, before the measure)

Code: branch `rust-forward`, commit 62e18d3. One core (`forms-1`, seed 1),
200 examples of `val`.

| the engine reads | largest difference | decisions that differ |
|---|---|---|
| the core as trained | 4.3e-06 | 0 |
| one weight moved by 0.01 | 4.9e-04 | 0 |
| local heads read as global | 1.0e+01 | 71 |

The comparison moves when it should, but one moved weight stays under the
1e-3 the rule allowed: that bound would have let it through. **The rule's
bound is tightened to 1e-4 before the measure is read**; prediction 3 now
stands on that bound.

A first calibration was launched wrongly (the option reached the script
as one word and was ignored, so all three lines were equal): the script
now refuses an option it does not know.

Seen while calibrating: the first engine took 51 ms an example for 3.6 by
PyTorch on the Mac, since a sum in one running total cannot use wide
registers. With eight running sums it takes 17.6 ms, same numbers. That
was changed before the measure; the Ryzen's figures are the ones read.

## Reading (2026-12-24, on the Ryzen, commit 62e18d3)

Five cores of `forms-1`, 2,000 examples of `val` each (217 tokens on the
median, 404 for the longest), one thread.

| core | largest difference | decisions that differ | ms, PyTorch | ms, engine |
|---|---|---|---|---|
| seed 1 | 9.7e-06 | 0 | 7.39 | 20.74 |
| seed 2 | 2.9e-05 | 0 | 7.46 | 20.80 |
| seed 3 | 1.1e-05 | 0 | 7.43 | 20.82 |
| seed 4 | 8.8e-06 | 0 | 7.44 | 20.89 |
| seed 5 | 8.1e-06 | 0 | 7.49 | 21.05 |

Calibration on the same 2,000 examples, seed 1: one weight moved by 0.01
gives 3.0e-03, local heads read as global give 12.7 and 732 decisions.

| one core, one example | engine | Python with PyTorch |
|---|---|---|
| start to first answer | 0.01 s | 1.33 s |
| peak memory | 8.3 MB (9.6 MB over 2,000 examples) | 265 MB |
| program on disk | 534 KB stripped | about 600 MB of PyTorch |
| core on disk | 2.65 MB | 2.80 MB |

The rule holds at its tightened bound (2.9e-05 for 1e-4, no decision
differs) and the seven predictions hold. The engine takes 2.8 times
PyTorch's time per example; nothing was tuned beyond the sum, and the
attention still computes every token of the last layer though only the
first is read.

Not measured here: energy per question, the Read core, the tokens (still
given by Python), and the loop. Next by the plan: the tokens of `words.py`
in the engine, with the same equality test on ids.
