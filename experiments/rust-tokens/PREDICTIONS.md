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

## Reading of measures 1 to 3 (2026-12-24, on the Mac, commit 6c16e8f)

Six contexts were run, not the four announced: on each side of a name and
at the opening of a question were added before the first run.

**With Rust's standard predicates alone** (first complete run):

- Measure 1: 12,326 scalar values differ somewhere. Alone or inside a word,
  about 1,120 to 1,300 (numbers Python does not count as digits, four
  control characters Python counts as spaces); on either side of a name,
  12,198 (what a word character is).
- Measure 2: 0 of 29,535 examples differ, with the Evaluate vocabulary, with
  the Read vocabulary, and with the Read vocabulary on questions that name
  an option again.
- Measure 3: 3 of 92,490 real passages differ, all in the cities corpus;
  0 in the GDPR half (736), DORA (1,712), the Fed report (239), the novel
  (3,503) and the languages corpus (19,824).

**With tables generated from Python** (`experiments/rust-tokens/tables.py`,
Unicode 15.0.0: space, decimal, digit, word character, uppercase): 0 scalar
values differ, lowercasing included (the vocabulary of the measure holds
every lowercase form a single character can take); 0 examples; 0 real
passages.

Calibration, each break seen by the hand-written fixture; on 2,000 examples
of `val`, Evaluate vocabulary then Read vocabulary:

| broken on purpose | examples that differ |
|---|---|
| a rank given to the next name | 2,000 and 396 |
| a number read as a word | 1,995 and 1,995 |
| a day's role dropped | 0 and 696 |
| the asked option ignored | 0 and 2,000 |
| whole names not joined | 1,356 and 0 |
| an opening word never read as a name | 0 and 0 |

The last line is a limit of the measure on `val`: no question there opens
on a name the vocabulary lacks. Only the fixture covers that branch.

Predictions so far: 1 holds; 2 is missed (12,326 for fewer than 2,000: I
had not counted the word characters of the name boundary); 3 holds; 4 is
missed by 3 passages. Measure 4, the cost and the rule follow with the
Ryzen's figures.

## Correction after an independent review (2026-12-24, commit 4117b54)

The line above that says "0 scalar values differ, lowercasing included" was
wrong. The measure's vocabulary held only the lowercase forms Python lowers
to, so it could not see the engine lowering a character that Python leaves
as it is. A reviewer given only the diff found it by running both: Rust's
`to_lowercase` follows a later Unicode than Python 3.12 and lowers 55
scalar values Python does not (U+A7CB to ɤ, U+A7DC to ƛ, and others).

What changed:

- Lowercasing now comes from a table generated from Python, like the five
  character classes. A word outside ASCII is always one character, so each
  character is lowered alone.
- The measure was remade: the vocabulary holds every scalar value outside
  ASCII and every lowercase form, so a character alone gets the id of
  whatever it is lowered to. Calibrated by putting Rust's own lowering
  back: 55 of 1,111,936 differ. With the table: 0.
- The engine is asked in raw UTF-8, not in escaped JSON as before.
- Real text is cut into pieces of at most 80 words, so every piece is read
  whole by the core: 104,048 pieces, all compared in full, 0 differ. Before,
  a passage too long for the core was dropped on both sides and only its
  six-word question was compared; how many were is not known.
- A vocabulary Python would not build is refused (special tokens out of
  place, a word twice, one date role without the other), instead of giving
  other ids than Python.
- The path from text is now in the engine's own tests (ids of the excerpts
  that fit whole, then the logit), and a test keeps the token fixtures equal
  to what `words.py` writes today.

Also by that reviewer, all equal: 192,000 generated cases mixing names,
months, ordinals, digits of several scripts, spaces of six kinds and
several question marks, under eight vocabulary shapes.

Left as it is and said in the program's own text: the run stops at the
first line it cannot answer; a lone surrogate, which is not a scalar value,
is refused where Python would read it.

## Reading of measure 4 and of the cost (2026-12-24, on the Ryzen, commit 4117b54)

Five Evaluate cores, 2,000 examples of `val` each, the engine given the
text: largest difference of logits 9.7e-06, 2.9e-05, 1.1e-05, 8.8e-06 and
8.1e-06, no decision differs. These are the figures of `rust-forward` to
the last digit: the ids are the same, so the pass is.

| | pass alone (ids given) | tokens and pass (text given) |
|---|---|---|
| ms an example, seed 1 | 20.67 | 20.60 |
| stripped binary | 534 KB | 711 KB |

**The rule holds**: no id differs in measures 1, 2 and 3 as remade after
the review, and measure 4 keeps its bound.

Predictions: five of seven. 1 holds (differences with Rust's own
predicates). 2 is missed (12,326 scalar values for fewer than 2,000).
3 holds. 4 is missed (3 real passages differed at the first run). 5 holds.
6 holds narrowly (177 KB added for 200 allowed; the tables are most of
it). 7 holds (the tokens cost nothing measurable beside the pass).

What the predictions did not ask and the review showed: my first measure
of lowercasing could not see its own blind spot. An equality measure is
now calibrated on each thing it claims, lowercasing included.
