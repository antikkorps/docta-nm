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
in the question and in the excerpts, whatever rank their place gave them.
The other option keeps its rank. A question with nothing after its question
mark reads exactly as before (tested). The option is chosen by code: the
loop asks each option in turn; no ground truth enters.

Same data as the comparison-wordings arm, byte for byte (its `twins`
files), date roles, three epochs, seeds 2 and 3. The reference is that arm
on the same seed.

## Predictions

- **A1.** On each kept core, `diagnose.py` finds at most 2 % of "other
  option" for every comparison wording and both places.
- **A2.** Each of val's six comparison wordings is at 90 or more at epochs
  2 and 3, on both seeds. (Reference: seed 3 at epoch 3 has 71.6 and 83.6.)
- **A3.** val exact answer at epoch 3 is 85 or more on both seeds
  (reference: 85.8 and 85.2).

Epoch 1 is reported, not predicted: the other way of failing (another
number about the asked option) is not treated here. Nor are the guild and
the seat, whose val wordings swing for another reason; that is the
question grammar's work.

## What follows

- A1 and A2 held: the role stays (Read's recipe takes `--asked-role`), and
  the question grammar is built with it.
- A1 missed: the first option is read for another reason than the rank of
  the asked name; the arm is read cell by cell before anything else.
- A1 held, A2 missed: what remains is read by `diagnose.py` ("something
  else"), and belongs with the grammar.

No tour follows this arm either way: val's wordings of the guild and of
the seat are a known weakness until the grammar is in.
