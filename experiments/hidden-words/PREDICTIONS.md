# Hidden words: reading a fact whose wording does not help

Written before any code is run (2026-12-19 evening).

## Diagnosis

`experiments/question-grammar`, "Diagnosis of the seat": on nine cores of
nine, val's seat question is read at 100 % where the source says the
question's word again ("Y is the seat of X") and at 73.6 to 100 % where it
says none ("X sits in Y"). The wrong word is read in a sentence that does
not name the subject (51 of 55 on one core). Train holds many sentences
without an echo, but there the question's phrase and the sentence's are
seen ones, a few per predicate, and can be learnt as pairs.

## Hypothesis

A core that pairs phrases has nothing to pair on a wording never met. What
still leads to the answer is the subject, and what is asked. A core made to
answer, in training, with the words of a sentence hidden from it must learn
that way of reading; it should then read "X sits in Y" on every seed.

What may defeat it: with the words hidden the fact asked can no longer be
told from another fact about the same subject, and the target becomes
noise; the core may also learn to read hidden words and nothing else.

## Arms

Read on the data of `question-grammar` (qg-1, forms on), date roles and
asked-option role, seeds 2 and 3, three epochs. Reference: qg-1's own
cores. One option changes, in training only; val is read whole, as always.

- **H-words**: in each excerpt body, every plain word (not a name, a
  number, a role or a mark) is read as unknown with probability 0.2, drawn
  again each time the example is seen.
- **H-sentences**: in each excerpt body, every sentence has all its plain
  words read as unknown with probability 0.25.

The question and the titles are left as written. The two arms run one
after the other; neither value was tuned.

## Predictions, the same for each arm, read with `question-grammar/by_sentence.py` and `by_form.py`

- **H1.** Kept cores: val's seat question where the source does not echo it
  ("X sits in Y", 349 examples) is read at 97 % at least, on both seeds
  (reference: 100.0 and 86.2).
- **H2.** val's bare one-hop questions: the lowest of the nine wordings is
  at least 90 at epochs 2 and 3, on both seeds (reference: 94.1, 98.1 and
  82.0, 86.9).
- **H3.** Nothing is paid elsewhere: at epoch 3, each of the nine one-hop
  wordings and of the six comparisons, bare, is within 2 points of the
  reference or above it, on both seeds; the seat aside.

Reported, not predicted: val exact answer; the two-hop wordings; the
examples where no sentence names both the subject and the answer.

## What follows

- An arm holds H1 to H3: it is run on five seeds; if it holds there, the
  option is proposed for Read's recipe with the forms, and the full tour
  to Franck.
- Both miss H1: hiding words does not teach that way of reading; the next
  lever is in the data (relation phrases many and rare, so that pairs
  cannot be learnt), which is the vocabulary track.
- H1 held and H3 missed: the share is too high; read by wording before
  another run.
