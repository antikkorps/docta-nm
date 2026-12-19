# comparison-wordings: three more ways to ask each comparison

Written 2026-12-19 06:22, before the arm's data are built.

The question-wordings arm closed the swing of a single predicate asked in a
held wording, and left val's comparison wordings as the largest swing on
val (`experiments/question-wordings`, reading of 2026-12-19). No tour is
run while that weakness is untreated (Franck's standing rule).

## Diagnosis, before any change

`diagnose.py` runs a saved Read core on val's comparisons and sorts what it
copies: the value of the option asked, the value of the other option, or
something else. Read is asked a comparison once per option ("Of A or B,
which lies higher? B"); the answer only scores the reading. It must be run
from the commit that trained the core: an older commit reads dates without
their roles and gives other numbers.

Four kept cores (seeds 2 and 3 of the date-roles arm and of the
question-wordings arm), val wording "Of {s} or {o}, ...?". Two ways of
failing, and no third:

1. **The first option named is read, whichever is asked.** When it fails
   this way, a wording is right at 99 to 100 % when the first option is
   asked and at 0 to 7 % when the second is: the core reads the first
   name's value and ignores the name that follows the question.

   | core | wording | asked first | asked second |
   |---|---|---|---|
   | wordings, seed 2 | more members | 99.3 | 0.0 |
   | wordings, seed 2 | founded earlier | 55.7 | 0.2 |
   | date roles, seed 3 | more members | 99.3 | 6.7 |
   | date roles, seed 3 | founded earlier | 98.9 | 0.5 |
   | date roles, seed 3 | born earlier | 99.6 | 1.2 |

2. **Another number about the asked option is read**: its population or
   its height where the year or the elevation is asked.

   | core | wording | share read as "something else" |
   |---|---|---|
   | wordings, seed 2 | founded earlier | 44 to 46 |
   | wordings, seed 2 | lies higher | 25 to 31 |
   | wordings, seed 2 | born earlier | 22 to 24 |
   | date roles, seed 2 | lies higher | 23 to 40 |
   | date roles, seed 2 | larger population | 9 to 21 |

Where neither happens the wording is at 97 % or more for both places. The
measure moves when it should (the tables above) and stays put when it
should not (the wordings, seed 3 core: every wording at 95 % or more but
one place of one wording, 88.9).

## Hypothesis

Train asks each comparison in three sentences, and in two of them the two
names close the sentence, just before the option. A core can learn each
sentence's own places instead of the name after the question mark, and what
is compared from where the words sit. On a fourth sentence (val's) it then
falls back on the first name, or on another number of the right subject.
More sentences, with the names in other places, leave it the option's name
and the compared words as the only constant signals.

## The arm

One change: `--comparison-weight 0.5`. Half of train's and test's
comparisons, answerable or not, take one of three added wordings of their
predicate:

- "Was {s} or {o} founded earlier?" ("Does {s} or {o} lie higher?", "Is {s}
  or {o} taller?"): the names inside the sentence;
- "Is it {s} or {o} that was founded earlier?": the names before what is
  compared;
- "Compare {s} and {o}: which was founded earlier?": an order, "and"
  between the names.

The words that say what is compared stay those of the seen wordings: the
places change, nothing else. No added wording starts with val's "Of" or
ood's "Which of". The two names keep their order, the answer and the facts
do not move, no source moves, val and ood do not change (tested, and each
test checked by breaking the code on purpose).

Everything else is the question-wordings arm: same worlds, same options
(`--question-weight 0.5` included), Read with date roles, three epochs,
seeds 2 and 3. The reference is the question-wordings arm on the same
seed.

## Predictions

- **C1.** Each of val's six comparison wordings is at 85 or more at each of
  the three epochs, on both seeds. (Before: at the level of a coin at some
  epoch on four seeds of five.)
- **C2.** On each kept core, `diagnose.py` finds for every wording and both
  places at most 5 % of "other option" and at most 10 % of "something
  else".
- **C3.** W1 and W2 hold again: "How many inhabitants does {s} have?" at 95
  or more and "What is the guild of {s}?" at 80 or more at each epoch, both
  seeds.
- **C4.** val exact answer at epoch 3 is 84 or more on both seeds
  (question-wordings arm: 72.9 and 85.9; comparisons are 7 354 of the
  19 634 answer examples of val).

The val chain wordings are reported, not predicted: within one seed they
move by up to 20 points from one epoch to the next.

## What follows the reading

- C1 to C4 held: the option goes into the recipe at 0.5 with the rule-side
  work it needs (the export of the added comparisons, the rules that spot a
  comparison), reviewed, and the full tour is launched. This extends to
  this arm what Franck decided for the question-wordings arm; he is asked
  to confirm it while the arm runs.
- C1 or C2 missed: no tour. The failing wordings are read by way of
  failing (table 1 or table 2 above) and the next arm treats that way.
- C3 or C4 missed with C1 and C2 held: no tour; val is read wording by
  wording to find what moved, and the next arm is written from it.
