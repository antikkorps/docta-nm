# The tokens in Rust

## Why

Second piece of the engine (roadmap item 11), after the forward pass
(`experiments/rust-forward`): the token ids were still given by Python.
`words.py` turns a question and its excerpts into the ids a core reads:
words of the vocabulary, numbers, the question's names as ranks, and, when
the core's vocabulary says so, a date's roles and the asked option. A core
is only as right as its tokens, so the engine must give the same ids as
Python on every text, not on most.

## What is written

- `docta_train.export_core` also writes the vocabulary and the two settings
  the tokens depend on (whole-name ranks, and what the vocabulary itself
  says of date roles and the asked option). Format `docta-core-v2`.
- The engine reads a question and its excerpts (JSON, as `search()` gives
  them) and answers the logit: `docta-engine evaluate CORE` now takes text.
  The ids stay available for the equality test.
- No dependency is added: the word pattern and the name pattern of
  `reading.py` and `shortcut.py` are written by hand, not with a regular
  expression library.

## Where Python and Rust may part

Python's patterns are Unicode ones: `\s`, `\d`, `\b`, `str.isdigit`,
`str.isupper` and `str.lower` each follow Python's tables. Generated
worlds are ASCII; real text is not (quotes, accents, dashes). Rust's
standard predicates are close but not the same sets. This is measured
before it is trusted: every Unicode scalar value is put through both, in
each place a character can stand in the patterns, and the two lists of
ids are compared. Where they part, the engine carries the exception as a
table generated from Python, so the reference stays Python.

## Measure

1. Every scalar value (1,112,064), in four contexts (alone, inside a word,
   after a capitalised word, before a number): ids by Python and by the
   engine, with a vocabulary that holds a few non-ASCII signs.
2. Generated text: all examples of `val` (`forms-1`, about 29,500), with
   the Evaluate vocabulary (whole-name ranks) and with the Read vocabulary
   (date roles, asked option; the question is given Read's way for the
   comparisons).
3. Real text: the passages of the two frozen real corpora and of the GDPR
   measure half, each given as an excerpt to a question made of its first
   words, with both vocabularies.
4. End to end, five Evaluate cores, 2,000 examples of `val`: the logit from
   text by the engine against PyTorch's, as in `rust-forward`.

Calibration: the comparison must see a rank given to the wrong name, a
number read as a word, and one date role dropped; each is broken on
purpose in the engine once.

## Rule

The step holds if no id differs in 1, 2 and 3, and if 4 keeps the bound of
`rust-forward` (1e-4, no decision differs). One differing id anywhere
fails it: the cause is found and removed, not counted.

## Predictions (odds)

1. With Rust's standard predicates alone, measure 1 finds differences. 85 %
2. Those differences sit in fewer than 2,000 scalar values. 60 %
3. Measure 2 is equal at the first complete run, before any table. 70 %
4. Measure 3 is equal at the first complete run, before any table. 50 %:
   real text holds the characters where the tables part.
5. With the tables, the rule holds. 80 %
6. The tokens add less than 200 KB to the stripped binary. 75 %
7. Tokens and pass together stay within 1.1 times the pass alone per
   example. 70 %
