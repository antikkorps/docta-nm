# The Read core in Rust

## Why

Third piece of the engine (roadmap item 11), after the Evaluate core's pass
(`rust-forward`) and the tokens (`rust-tokens`). The Read core points at
the answer in what was read, and code copies the number or the name found
there with its source (`reader.py`). It is the same encoder with one score
per token and two pointers: the answer, and the name to search next.

## What is written

- `export_core` also writes a Read core (its `bridge` pointer, its kind).
- The engine scores every token, keeps the body words as candidates
  (`candidates`), takes the best, and copies what stands there (`extract`):
  the number, or the name with the capitalised words that follow it in the
  same source. `docta-engine read CORE` takes a question and its excerpts
  with their source ids, and which pointer is asked; it answers the text
  copied and the source, or nothing when no body word can be pointed at.
- `str.isalpha`, which `extract` asks of a word, joins the tables generated
  from Python.

## Measure

Five Read cores of `forms-1`, 2,000 examples of `val` each drawn by a fixed
seed, the question given Read's way when it compares (an option said
again), each example asked of both pointers: what Python's `ReadPredictor`
returns against what the engine returns, and the scores themselves.

- Equality of answers: the text copied and the source cited.
- Scores: the largest absolute difference over the candidates.
- Where an answer differs, the gap between the two best scores by PyTorch
  is printed: two scores closer than the numerical noise are a tie that
  either side may break.
- `extract` on its own, without a core: every scalar value as the word
  pointed at and as the word that follows a name, Python against the
  engine.

Calibration, each broken once on purpose in the engine: the bridge pointer
answered by the answer's weights; titles let in as candidates; a name
copied without the words that follow it.

## Rule

The step holds if, on each core and each pointer, every answer is the same
(text and source), or differs only where PyTorch's two best scores are
within 1e-4 of each other, each such case listed; if the largest
difference of scores is at most 1e-3 (a score is not squashed like the
logit of Evaluate, so the bound is the one of ten such sums); and if
`extract` alone never differs. `test` and `ood` are not read.

## Predictions (odds)

1. Largest difference of scores at most 1e-4 on every core. 70 %
2. No answer differs at all, ties included, on the 20,000 askings. 75 %
3. `extract` alone is equal at the first run, with the alphabetic table. 80 %
4. The rule holds. 85 %
5. The Read pass costs at most 1.15 times the Evaluate pass per example in
   the engine: one more norm over every token and two small heads. 70 %

## Reading (2026-12-25, commit 1d6ae5c)

Calibration first, on the Mac, one core (seed 1), 300 examples, 600 askings:

| broken on purpose | answers that differ | largest difference of scores |
|---|---|---|
| nothing | 0 | 1.9e-05 |
| the bridge pointer answered by the answer's weights | 204 | 27.9 |
| titles let in as candidates | 84 | 1.9e-05 |
| a name copied without the words that follow it | 12 | 1.9e-05 |

`extract` alone, every scalar value as the word pointed at, inside a name
and after one: 0 of 1,112,064 differ with the alphabetic table from Python;
120 differ when Rust's own predicate is put back (Roman numerals and
others it counts as letters).

On the Ryzen, five Read cores, 2,000 examples of `val` each, both pointers:

| core | askings | answers that differ | largest difference of scores |
|---|---|---|---|
| seed 1 | 4,000 | 0 | 3.2e-05 |
| seed 2 | 4,000 | 0 | 2.3e-05 |
| seed 3 | 4,000 | 0 | 4.2e-05 |
| seed 4 | 4,000 | 0 | 3.2e-05 |
| seed 5 | 4,000 | 0 | 4.5e-05 |

No answer differs, so no tie had to be looked at. The rule holds and the
five predictions hold.

Cost in the engine, per asking: 20.6 ms for Read against 20.5 ms for
Evaluate on the same machine and examples (1.01 times). PyTorch's 15.8 ms
on the Read line is not its time for one answer: the measure runs its model
twice there, once for the scores and once for the answer. The stripped
binary is 756 KB with the three pieces (534 KB with the pass alone, 711 KB
with the tokens).

Not covered: the loop that calls Evaluate and Read in turn, Confront, and
the search. The same cores answer the same thing one question at a time;
whether the whole loop does is the next measure.
