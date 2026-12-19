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
predicate (here for an elevation):

- "I wonder whether {s} or {o} lies higher: which one?": the names before
  what is compared, in an indirect question;
- "My question concerns {s} or {o}: which one lies higher?": the names far
  inside the sentence, what is compared after a colon;
- "One lies higher, {s} or {o}: which?": what is compared first, the
  asking word last.

What is compared is written word for word as the seen wordings write it.
The two names keep their order and stay around "or"; the answer and the
facts do not move, no source and no world moves, val and ood do not change
(tested on train and on test, each test checked by breaking the code on
purpose).

Everything else is the question-wordings arm: same worlds, same options
(`--question-weight 0.5` included), Read with date roles, three epochs,
seeds 2 and 3. The reference is the question-wordings arm on the same
seed. The pairing by seed is loose, as it was for that arm: a new word in
the vocabulary shifts the ranks after it, so the same seed does not start
from the same weights.

## Two independent reviews, before the data (2026-12-19 06:41)

The wordings above are the third set. What the reviews of the diff found:

- **A wording with "and" between the names was no comparison for the
  rules**, which know one by "{s} or {o}". The builder of Evaluate's
  examples would have dug on that wording alone and doubled its weight in
  Read's data. Every added wording keeps "{s} or {o}" (tested); the added
  wordings are exported in a list of their own; a test asks every wording,
  seen and added, with one-word and two-word names: the rules find its two
  names, call no template word a name, and need its two facts.
- **Wordings put the names where val's or ood's are**, first from the
  start of the sentence (val's has one word before the first name, ood's
  two), then, in the second set, from its end: one ended as val's does
  after the names, one as ood's does for three predicates. A core taught
  val's places would pass C1 without reading the name after the question
  mark, and ood would be judged on a near twin. Every added wording now has
  at least three words before the first name, and from the first name on
  none has val's or ood's structure (both tested, with the repository's
  own notion of a structure). The second wording ends nearly as seen
  wording 2 does ("{s} or {o}: which lies higher?"), which train already
  showed.
- **A question must fit no other comparison's template.** "My question
  concerns {s} or {o}: which lies higher?" fitted seen wording 2 with "My
  question concerns Varnelle" as its first name, and the rules read it so;
  "about" in its place was a hedge word of the sources. Two guards of the
  repository caught them; the wording says "concerns" and "which one", and
  a test of the step now keeps every added wording from fitting another
  comparison.
- **"does ... lie" for "lies" would have changed the search.** The search
  reads the question's own words and does not stem: one wording of three
  predicates would have found other excerpts. The added wordings keep the
  seen words of what is compared (tested).

Known and left: the three small structures that draw a wording
(`what_names`, `more_questions`, `more_comparisons`) are near copies, to be
factored with the recipe, bytes compared.

## A check on the data, before any training

Read learns only from the excerpts Evaluate's label calls enough, found by
a search on the question's words. `reach.py` counts, wording by wording,
the share of train's answerable comparisons that give Read its two
examples. On the reference arm's data the three seen wordings already
differ: "Tell me which ...: {s} or {o}?" reaches Read 2 to 16 points less
often than the other two (59.9 to 88.7 % against 67.7 to 90.8 %).

- **D1.** Each added wording reaches Read no less than 5 points under the
  weakest seen wording of its predicate. If one falls under, nothing is
  trained: the wording is thinner in Read's data than in train, and the
  arm is rewritten or the gap stated first.

## D1 missed on the first data, nothing trained (2026-12-19 08:42)

The arm's data were built once with "Now, is it {s} or {o} that lies
higher, would you say?" as the first wording. `reach.py` stopped the arm
before any training: that wording gave Read its two examples for 37 to 69 %
of its comparisons, where the seen wordings of the same predicates give 61
to 91 % and the two other added wordings 67 to 90 %.

The cause, measured with `reach_proxy.py` (a minute on 3 000 comparisons;
on the wordings already built it gives reach.py's shares within a few
points): the search weighs a question's rare words most and the builder
keeps few excerpts. "is", "it", "that", "now", "so", "tell", "then" are
written by the sources; "wonder", "whether", "question", "concerns",
"which", "one" are not, and cost nothing.

| wording, on the proxy | founded | population | born | higher | members | taller |
|---|---|---|---|---|---|---|
| seen 1 and 2 | 74.6 | 67.8 | 86.5 | 83.5 | 72.6 | 91.3 |
| seen 3 ("Tell me ...") | 65.2 | 61.6 | 83.2 | 73.5 | 62.8 | 90.7 |
| "Now, is it ... that ..., would you say?" | 38.7 | 48.2 | 63.7 | 41.6 | 40.7 | 70.1 |
| "Please tell me whether ..., then?" | 60.2 | 60.6 | 81.8 | 69.3 | 56.6 | 89.5 |
| "I wonder whether ...: which one?" | 74.6 | 67.8 | 86.5 | 83.5 | 72.6 | 91.3 |
| the two other added wordings | 74.6 | 67.8 | 86.5 | 83.5 | 72.6 | 91.3 |

The first wording is now "I wonder whether {s} or {o} lies higher: which
one?", and a test keeps every added wording from writing, outside what is
compared and "or", a word the sources write. With it the three added
wordings search exactly as seen wordings 1 and 2 do: the arm changes the
question Read reads and nothing of what it reads with it. D1 is checked
again on the rebuilt data.

Noted for the exchange track, not treated here: a polite or wordy question
finds its sources less well than a bare one, by the search alone ("Tell
me" already costs up to 10 points of reach).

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

- C1 to C4 held: the option goes into the recipe at 0.5 with the
  rule-side work done before the arm (see the reviews above), and the full
  tour is launched. This extends to
  this arm what Franck decided for the question-wordings arm; he is asked
  to confirm it while the arm runs.
- C1 or C2 missed: no tour. The failing wordings are read by way of
  failing (table 1 or table 2 above) and the next arm treats that way.
- C3 or C4 missed with C1 and C2 held: no tour; val is read wording by
  wording to find what moved, and the next arm is written from it.
