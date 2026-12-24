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
