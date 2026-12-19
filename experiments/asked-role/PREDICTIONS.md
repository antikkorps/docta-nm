# asked-role: the option a comparison asks about, as one token

Written 2026-12-19 12:39, before any training. Franck's decisions of 2026-12-19: this
short arm is run if useful, and it may be public.

## What is treated

Read is asked a comparison once per option, the option's name after the
question: "Of A or B, which lies higher? B". The comparison-wordings arm
(`experiments/comparison-wordings`) found that on a wording never read a
core reads the first option named whichever is asked, and that three more
train wordings lift the comparisons without ending it: on seed 3's kept
core the first option is still read for 54.1 % of "lies higher" and 31.8 %
of "founded earlier" when the second is asked.

A name of the question is read as its rank there (`<name_1>`, `<name_2>`),
in the question and in the excerpts, and the option after the question
takes its name's rank. So "which one is asked" is "which rank stands last":
it depends on the order of the names and on the place of the option, both
of which a wording moves.

## The arm

One change, in how Read's input is written (`fit_read --asked-role`): the
words of the option named after the question mark are the token `<asked>`,
in the question and in the excerpts. The asked option takes no rank, so
the other one is ranked first whichever was named first: no token tells
their order any more. A question with nothing after its question mark
reads exactly as before (tested). The option is chosen by code: the
loop asks each option in turn; no ground truth enters.

Same data as the comparison-wordings arm, byte for byte (its `twins`
files), date roles, three epochs, seeds 2 and 3. The reference is that arm
on the same seed.

## Predictions

- **A1.** On each kept core (the epoch of best val exactness, whichever it
  is), `diagnose.py` finds at most 2 % of "other option" for each of val's
  six comparisons and both places. It is run from the arm's own commit: an
  older one would serve the core without its role, and say nothing.
- **A2.** Each of val's six comparison wordings is at 90 or more at epochs
  2 and 3, on both seeds. (Reference: seed 3 at epoch 3 has 71.6 and 83.6.)

Reported, not predicted:

- val exact answer at epoch 3 (reference: 85.8 and 85.2). Read's noise on
  the GPU is about 4 points and the same seed does not start from the same
  weights once the vocabulary has one more word: a threshold a point away
  would hold or miss by chance.
- Epoch 1: the other way of failing (another number about the asked
  option) is not treated here.
- The guild and the seat, whose val wordings swing for another reason;
  that is the question grammar's work.

## After the independent review, before any training (2026-12-19 13:53)

- The role marked every word after the question mark: a particle of a name
  ("University of Velmin") would have made every "of" the asked option. It
  now marks names only, and only names the question holds; a word both
  options hold ("Kelda Bridge or Dorn Bridge") is left its rank. The arm's
  data have none of these (checked on its 53 054 comparison examples); the
  real-text and delexicalised comparisons do.
- The other option's rank still told the order of the names (`<name_1>`
  when the asked one came second, `<name_2>` when first). It is now ranked
  as if the asked option were not there.
- The option after the question mark is written in two places (Read's data
  and the loop) and read in a third: a test now ties the three.

## What follows

- A1 and A2 held: the role stays (Read's recipe takes `--asked-role`), and
  the question grammar is built with it.
- A1 missed: the first option is read for another reason than the rank of
  the asked name; the arm is read cell by cell before anything else.
- A1 held, A2 missed: what remains is read by `diagnose.py` ("something
  else"), and belongs with the grammar.

No tour follows this arm either way: val's wordings of the guild and of
the seat are a known weakness until the grammar is in.

## Reading (2026-12-19 16:14)

Arm run from 6ba6aa4 on the data of `comparison-wordings` (cw-1), seeds 2
and 3, three epochs; the core kept is epoch 3 on both seeds. The reference
is the same data and seeds without the role.

**A1 held.** Kept cores, val's six comparisons, asked first and asked
second: the other option is read for 0.0 to 0.7 % of the questions on both
seeds (at most 2 % predicted). Without the role, seed 3's kept core read
the first option for 54.1 % of "lies higher" and 31.8 % of "founded
earlier" when the second was asked.

**A2 held.** Lowest and highest of val's six comparison wordings, exact
answer:

| seed | epoch | with the role | without |
|---|---|---|---|
| 2 | 1 | 93.1 – 99.6 | 28.9 – 72.9 |
| 2 | 2 | 98.1 – 99.9 | 67.3 – 97.0 |
| 2 | 3 | 99.3 – 99.9 | 91.2 – 100.0 |
| 3 | 1 | 96.5 – 99.9 | 42.1 – 99.5 |
| 3 | 2 | 97.7 – 99.7 | 98.0 – 99.8 |
| 3 | 3 | 97.9 – 99.9 | 71.6 – 99.7 |

Reported, not predicted:

- val exact answer, epochs 1, 2, 3: seed 2 86.1, 86.0, 86.7 (without: 68.9,
  76.8, 85.8); seed 3 86.5, 86.5, 87.1 (without: 78.2, 84.7, 85.2).
- Epoch 1 already holds: the role is read from the first epoch.
- What is left on comparisons is "something else", not the other option:
  3.0 % of "lies higher" asked second on seed 3, under 1.3 % elsewhere.
- The seat still swings: 95.4, 77.2, 87.1 on seed 2 and 97.3, 82.5, 88.0
  on seed 3. The guild: 96.0, 98.3, 99.4 and 100.0, 92.8, 99.3. These are
  not comparisons; the role does not touch them.

What follows, as written above: the role stays and the question grammar
is built with it. No tour: the seat's val wording is the known weakness
the grammar treats.
